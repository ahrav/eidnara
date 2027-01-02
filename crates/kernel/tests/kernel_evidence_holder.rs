//! The holder of an evidence row at the Kernel's own surface (issue #2142): what a held ingest is refused for, and which
//! of the rows that a store can hold name a project. `daemon/tests/evidence_holder.rs` holds the production writers.

use std::num::NonZeroUsize;
use std::os::unix::ffi::OsStrExt as _;
use std::time::{Duration, Instant};

use kernel::source_identity::Occurrence;
use kernel::{
    ArtifactDestination, ArtifactErrorKind, ArtifactHandle, ArtifactIngestRequest,
    ArtifactStorageStep, CommitIntent, DecisionEventPayload, DecisionEventSpec, DecisionSpec,
    DomainSpec, Envelope, KernelError, KernelStore, ObservationPayload, ObservationSpec,
    ProjectScope, ProviderEgress, ScopeSpec, ScopeTermSpec, Sensitivity, SourceDescriptorPolicy,
    SourceDescriptorRequest,
};
use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};
use storage::log_sync_fault::{LogSyncFault, fail_log_writes, install_log_sync_faults};

#[path = "support/eligibility_fixture.rs"]
mod eligibility_fixture;
use eligibility_fixture::decision;

const DOMAIN: &str = "domain";
const TEXT: &str = "Keep the harbour lights on until the last boat is in.";

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "holder-test".to_owned(),
        operation_key: key.to_owned(),
        request_digest: format!("{:x}", Sha256::digest(key)),
        actor: "test".to_owned(),
        cause: "proof".to_owned(),
    }
}

/// An ingest of [`TEXT`] as the evidence `id` under the operation key `key`.
fn request(key: &str, id: &str) -> ArtifactIngestRequest {
    ArtifactIngestRequest {
        intent: intent(key),
        payload: TEXT.as_bytes().to_vec(),
        evidence_id: id.to_owned(),
        object_id: format!("object-{id}"),
        object_kind: "evidence".to_owned(),
        domain_id: DOMAIN.to_owned(),
        source_kind: "messages".to_owned(),
        source_id: format!("source-{id}"),
        source_revision: 1,
        media_type: "text/plain".to_owned(),
        retention_class: "canonical".to_owned(),
        retain_until: None,
        asserted_sensitivity: Sensitivity::Normal,
        provider_egress: ProviderEgress::LocalOnly,
        provenance: None,
    }
}

fn term(dimension: &str, value: &str) -> ScopeTermSpec {
    ScopeTermSpec {
        dimension: dimension.to_owned(),
        operator: "exact".to_owned(),
        exact_value: Some(value.to_owned()),
        ..ScopeTermSpec::default()
    }
}

/// A store whose scopes `ours`, `theirs`, `hers`, `either` and `none` name the first project, the second, the first for
/// one principal, a set of both, and no project.
struct Fixture {
    dir: tempfile::TempDir,
    store: KernelStore,
    /// The digests of the two projects' directories.
    ours: String,
    theirs: String,
}

impl Fixture {
    fn open() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let [ours, theirs] = ["harbour", "lighthouse"].map(|name| {
            let root = dir.path().join(name);
            std::fs::create_dir(&root).unwrap();
            let root = root.canonicalize().unwrap();
            format!("{:x}", Sha256::digest(root.as_os_str().as_bytes()))
        });
        let store = KernelStore::open(dir.path().join("kernel")).unwrap();
        let either = ScopeTermSpec {
            operator: "set".to_owned(),
            exact_value: None,
            set_values: Some(vec![ours.clone(), theirs.clone()]),
            ..term("project", "")
        };
        let scopes = [
            ("ours", vec![term("project", &ours)]),
            ("theirs", vec![term("project", &theirs)]),
            (
                "hers",
                vec![term("project", &ours), term("entity", "principal:ada")],
            ),
            ("either", vec![either]),
            ("none", vec![term("entity", "principal:ada")]),
            ("longer", vec![term("project", &format!("{ours}0"))]),
        ];
        let seeded = store.commit(intent("seed"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: DOMAIN.to_owned(),
                object_id: "domain-object".to_owned(),
                name: "fixture".to_owned(),
                source_kind: "fixture".to_owned(),
                source_id: DOMAIN.to_owned(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            for (scope, terms) in &scopes {
                envelope.insert_scope(ScopeSpec {
                    scope_id: (*scope).to_owned(),
                    object_id: format!("scope-{scope}"),
                    domain_id: DOMAIN.to_owned(),
                    source_kind: "fixture".to_owned(),
                    source_id: (*scope).to_owned(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                    terms: terms.clone(),
                })?;
            }
            Ok(String::new())
        });
        seeded.unwrap();
        Self {
            dir,
            store,
            ours,
            theirs,
        }
    }

    /// The evidence rows, the receipts, the commits and the reservations that stand.
    fn counts(&self) -> [i64; 4] {
        let path = self.dir.path().join("kernel/kernel.sqlite");
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        [
            "evidence_meta",
            "operation_receipts",
            "commit_log",
            "artifact_ingestion_reservations",
        ]
        .map(|table| {
            let sql = format!("SELECT COUNT(*) FROM {table}");
            db.query_row(&sql, [], |row| row.get(0)).unwrap()
        })
    }

    fn holder(&self, evidence_id: &str) -> Option<String> {
        self.store.evidence_holder(evidence_id).unwrap()
    }
}

/// Publishes a descriptor of the message `id` under `scope`, which cites the evidence.
fn describe(
    envelope: &mut Envelope<'_>,
    evidence_id: &str,
    id: &str,
    scope: Option<&str>,
) -> Result<String, KernelError> {
    let project = "a".repeat(64);
    let identity = [
        ("project_id", project.as_str()),
        ("harness", "pi"),
        ("session_id", "session"),
        ("message_id", id),
        ("block_index", "0"),
    ];
    let published = envelope.publish_source_descriptor(&SourceDescriptorRequest {
        occurrence: Occurrence {
            class: "messages",
            identity: &identity,
            revision: "1",
            representation: "text",
            span: None,
        },
        source_policy: SourceDescriptorPolicy::Native,
        domain_id: DOMAIN,
        scope_id: scope,
        evidence_id,
        artifact_digest: &format!("{:x}", Sha256::digest(TEXT)),
        buffer: TEXT,
        sensitivity: Sensitivity::Sensitive,
        observed_at: 1,
        expected_head: None,
        outcome: None,
    });
    published
        .map(|published| published.object_id)
        .map_err(|_| KernelError::InvalidInput)
}

/// Rejects a holder that the ingest takes and does not check, and a refusal that leaves a part of the ingest.
#[test]
fn a_held_ingest_the_store_cannot_read_back_commits_nothing() {
    let fixture = Fixture::open();
    let store = &fixture.store;
    let ours = ProjectScope::new(&fixture.ours).unwrap();
    let their_key = format!("{}:artifact_ingest:upload", fixture.theirs);
    let standing = fixture.counts();
    // The object of the one payload that every request of this test offers.
    let digest = format!("{:x}", Sha256::digest(TEXT));
    let objects = fixture.dir.path().join("kernel/artifacts/objects");
    let object = objects.join(&digest[..2]).join(&digest[2..]);
    for key in [their_key.as_str(), "source-evidence:unit"] {
        let refused = store.ingest_artifact_held_by(request(key, "held"), &ours);
        assert_eq!(
            refused.unwrap_err().kind(),
            ArtifactErrorKind::ReferenceCommit
        );
        assert!(!object.exists(), "{key}: a refused ingest keeps no bytes");
        let refused = store.ingest_exact_artifact_held_by(request(key, "held"), &ours);
        assert_eq!(
            refused.unwrap_err().kind(),
            ArtifactErrorKind::ReferenceCommit
        );
        assert!(!object.exists(), "{key}: a refused ingest keeps no bytes");
        assert_eq!(fixture.counts(), standing, "{key}");
        // The batch's own key is that of the row's commit. A descriptor under the second project's scope names it.
        for scope in [None, Some("theirs")] {
            let batch = vec![
                (request("source-evidence:first", "unheld"), None),
                (
                    request("source-evidence:second", "held"),
                    Some(ours.clone()),
                ),
            ];
            let refused = store.ingest_exact_artifacts_held_with(
                intent(key),
                batch,
                None,
                &mut None,
                |envelope, handles: &[ArtifactHandle]| match scope {
                    Some(_) => describe(envelope, &handles[1].evidence_id, "held", scope),
                    None => Ok(String::new()),
                },
            );
            assert_eq!(refused.unwrap_err(), KernelError::Conflict);
            assert_eq!(fixture.counts(), standing, "{key} {scope:?}");
        }
    }

    // Each held row is checked, wherever in the batch the one that does not read back stands, and an unheld one is not.
    let theirs = ProjectScope::new(&fixture.theirs).unwrap();
    for (scopes, commits) in [
        (["theirs", "theirs"], false),
        (["ours", "ours"], false),
        (["ours", "theirs"], true),
    ] {
        let batch = vec![
            (request("source-evidence:zero", "zero"), None),
            (request("source-evidence:one", "one"), Some(ours.clone())),
            (request("source-evidence:two", "two"), Some(theirs.clone())),
        ];
        // What an earlier call left in the slot says nothing of this one.
        let mut refused = Some(ArtifactErrorKind::Capacity);
        let ingested = store.ingest_exact_artifacts_held_with(
            intent("source-descriptor:three"),
            batch,
            None,
            &mut refused,
            |envelope, handles: &[ArtifactHandle]| {
                for (handle, scope) in handles[1..].iter().zip(scopes) {
                    let id = &handle.evidence_id;
                    describe(envelope, id, id, Some(scope))?;
                }
                Ok(String::new())
            },
        );
        if commits {
            assert_eq!((ingested.map(drop), refused), (Ok(()), None));
        } else {
            let mismatch = Some(ArtifactErrorKind::ReferenceCommit);
            assert_eq!(
                (ingested.map(drop), refused),
                (Err(KernelError::Conflict), mismatch)
            );
            assert_eq!(fixture.counts(), standing, "{scopes:?}");
        }
    }
    let held = [None, Some(&fixture.ours), Some(&fixture.theirs)];
    assert!(object.exists(), "the batch that committed keeps its bytes");
    assert_eq!(
        ["zero", "one", "two"].map(|id| fixture.holder(id)),
        held.map(Option::<&String>::cloned)
    );

    // A repeat replays the row that stands and does not check it.
    let earlier = || request("source-evidence:earlier", "earlier");
    let unnamed = store.ingest_artifact(earlier()).unwrap();
    let standing = fixture.counts();
    assert_eq!(
        store.ingest_artifact_held_by(earlier(), &ours).unwrap(),
        unnamed
    );
    assert_eq!(
        store
            .ingest_exact_artifact_held_by(earlier(), &ours)
            .unwrap(),
        unnamed
    );
    assert_eq!(
        (fixture.holder("earlier"), fixture.counts()),
        (None, standing)
    );

    // The refused key is free: its own project's ingest takes it, and an earlier build's repeats under one receipt with it.
    let taken = store.ingest_artifact_held_by(request(&their_key, "held"), &theirs);
    let taken = taken.unwrap();
    assert_eq!(fixture.holder("held"), Some(fixture.theirs.clone()));
    let standing = fixture.counts();
    let again = store.ingest_artifact_held_by(request(&their_key, "held"), &theirs);
    assert_eq!(again.unwrap(), taken);
    let earlier = store.ingest_artifact(request(&their_key, "held"));
    assert_eq!(earlier.unwrap(), taken);
    assert_eq!(fixture.counts(), standing);
}

/// Rejects a key read by its length or its case, a digest that opens the producer or one of the row's identities read as a holder, any observation of the evidence read as a descriptor, a route's descriptor or the first of two read as the publisher's, a
/// principal's term read as a project, a holder that ends with its descriptor or its row, and a later descriptor that
/// names or unnames a row of one commit.
#[test]
fn only_a_writers_own_words_name_a_holder() {
    let fixture = Fixture::open();
    let (store, ours) = (&fixture.store, fixture.ours.as_str());
    let held = Some(ours.to_owned());
    for (id, key, holder) in [
        ("route", format!("{ours}:artifact_ingest:upload"), &held),
        ("reviewer", format!("curcap:{ours}:store:job:1"), &held),
        (
            "short",
            format!("{}:artifact_ingest:upload", &ours[1..]),
            &None,
        ),
        ("upper", format!("{}:upload", ours.to_uppercase()), &None),
        ("long", format!("{ours}0:artifact_ingest:upload"), &None),
        ("alone", ours.to_owned(), &None),
        ("behind", format!("source-evidence:{ours}:upload"), &None),
    ] {
        store.ingest_artifact(request(&key, id)).unwrap();
        assert_eq!(&fixture.holder(id), holder, "{id}");
    }

    // A route's caller chooses the producer and the row's own identities: a digest that opens them names nobody.
    let theirs = fixture.theirs.as_str();
    for (key, holder) in [
        ("source-evidence:chosen".to_owned(), &None),
        (format!("{ours}:artifact_ingest:chosen"), &held),
    ] {
        let id = format!("{theirs}:{}", key.len());
        let mut chosen = request(&key, &id);
        chosen.intent.producer = format!("{theirs}:producer");
        chosen.source_id = format!("{theirs}:source");
        store.ingest_artifact(chosen).unwrap();
        assert_eq!(&fixture.holder(&id), holder, "{key}");
    }

    // The key of the row's own commit comes first, whatever a descriptor says.
    let described = store.commit(intent("source-descriptor:0"), |envelope| {
        describe(envelope, "route", "route", Some("theirs"))
    });
    described.unwrap();
    assert_eq!(fixture.holder("route"), held);

    let routes = format!("{}:commit:key", fixture.theirs);
    let by_route = [
        (Some("ours"), "source-descriptor:3"),
        (Some("theirs"), &routes),
    ];
    type Cited<'a> = &'a [(Option<&'a str>, &'a str)];
    // A descriptor's commit may open with the reviewer's prefix; it is no route's.
    let behind_a_prefix = format!("curcap:{}:write", fixture.theirs);
    let cases: [(&str, Cited<'_>, &Option<String>); 12] = [
        (
            "behind-a-prefix",
            &[(Some("ours"), &behind_a_prefix)],
            &held,
        ),
        ("uncited", &[], &None),
        (
            "beside-unscoped",
            &[
                (None, "source-descriptor:9"),
                (Some("ours"), "source-descriptor:10"),
            ],
            &None,
        ),
        (
            "twice",
            &[
                (Some("ours"), "source-descriptor:11"),
                (Some("hers"), "source-descriptor:12"),
            ],
            &held,
        ),
        ("one", &[(Some("ours"), "source-descriptor:1")], &held),
        ("principal", &[(Some("hers"), "source-descriptor:2")], &held),
        ("beside-a-route", &by_route, &held),
        (
            "of-a-route",
            &[(Some("ours"), &routes.replace("key", "other"))],
            &None,
        ),
        ("unscoped", &[(None, "source-descriptor:4")], &None),
        (
            "no-project",
            &[(Some("none"), "source-descriptor:5")],
            &None,
        ),
        ("a-set", &[(Some("either"), "source-descriptor:6")], &None),
        (
            "two",
            &[
                (Some("ours"), "source-descriptor:7"),
                (Some("theirs"), "source-descriptor:8"),
            ],
            &None,
        ),
    ];
    for (id, descriptors, holder) in cases {
        let evidence = request(&format!("source-evidence:{id}"), id);
        store.ingest_artifact(evidence).unwrap();
        for (scope, key) in descriptors {
            let message = format!("{id}-{key}");
            let described = store.commit(intent(key), |envelope| {
                describe(envelope, id, &message, *scope)
            });
            let descriptor = described.unwrap().result;
            if id == "one" {
                assert_eq!(&fixture.holder(id), holder, "{id}");
                let retired = store.commit(intent("retire"), |envelope| {
                    envelope.retire_observation(&descriptor)?;
                    Ok(String::new())
                });
                retired.unwrap();
            }
        }
        assert_eq!(&fixture.holder(id), holder, "{id}");
    }

    // A descriptor behind the row's commit counts for a row that was retained alone, as each above was, and for no other.
    let ordinary = request("another-writer:ordinary", "ordinary");
    store.ingest_artifact(ordinary).unwrap();
    let batch = vec![(
        request("source-evidence:batched", "batched"),
        ProjectScope::new(ours).ok(),
    )];
    let batched = store.ingest_exact_artifacts_held_with(
        intent("source-descriptor:batched"),
        batch,
        None,
        &mut None,
        |envelope, _| describe(envelope, "batched", "batched", Some("ours")),
    );
    batched.unwrap();
    for (id, scope, holder) in [("ordinary", "ours", &None), ("batched", "theirs", &held)] {
        let later = store.commit(
            intent(&format!("source-descriptor:later-{id}")),
            |envelope| describe(envelope, id, &format!("later-{id}"), Some(scope)),
        );
        later.unwrap();
        assert_eq!(&fixture.holder(id), holder, "{id}");
    }

    // A retired row keeps its holder, whether its key or its descriptor names it.
    for id in ["reviewer", "one"] {
        let retired = store.commit(intent(&format!("retire-{id}")), |envelope| {
            envelope.retire_evidence(&format!("object-{id}"))?;
            Ok(String::new())
        });
        retired.unwrap();
        assert_eq!(fixture.holder(id), held, "{id}");
    }

    // An observation of another writer that cites the evidence is no descriptor of it.
    let observed = store.commit(intent("observe"), |envelope| {
        envelope.insert_observation(ObservationSpec {
            observation_id: "observation".to_owned(),
            object_id: "observation-object".to_owned(),
            domain_id: DOMAIN.to_owned(),
            proposition_id: None,
            scope_id: Some("ours".to_owned()),
            anchor_id: None,
            evidence_id: Some("uncited".to_owned()),
            observation_kind: "code_present".to_owned(),
            payload: ObservationPayload {
                summary: "seen".to_owned(),
                classification: "code_present".to_owned(),
                detail: None,
            },
            observed_at: 1,
            dependencies: Vec::new(),
            source_kind: "fixture".to_owned(),
            source_id: "observation".to_owned(),
            source_revision: 1,
            sensitivity: Sensitivity::Sensitive,
        })?;
        Ok(String::new())
    });
    observed.unwrap();
    assert_eq!(fixture.holder("uncited"), None);
}

/// Rejects a read that trusts one copy of what a damaged store holds twice.
#[test]
fn a_damaged_row_or_descriptor_names_no_holder() {
    let fixture = Fixture::open();
    let store = &fixture.store;
    let theirs = format!("{}:artifact_ingest:upload", fixture.theirs);
    let ours = format!("{}:artifact_ingest:upload", fixture.ours);
    for (key, id) in [
        (theirs.as_str(), "theirs"),
        (&ours, "ours"),
        ("source-evidence:unit", "unit"),
    ] {
        store.ingest_artifact(request(key, id)).unwrap();
    }
    let other = request("source-evidence:other", "other");
    store.ingest_artifact(other).unwrap();
    let unscoped = request("source-evidence:unscoped", "unscoped");
    store.ingest_artifact(unscoped).unwrap();
    let renamed = request("source-evidence:renamed", "renamed");
    store.ingest_artifact(renamed).unwrap();
    let described = [
        ("unit", Some("ours")),
        ("unscoped", None),
        ("renamed", Some("ours")),
    ];
    for (id, scope) in described {
        let described = store.commit(intent(&format!("source-descriptor:{id}")), |envelope| {
            describe(envelope, id, id, scope)
        });
        described.unwrap();
    }
    assert_eq!(fixture.holder("unit"), Some(fixture.ours.clone()));
    assert_eq!(fixture.holder("renamed"), Some(fixture.ours.clone()));

    let db = Connection::open(fixture.dir.path().join("kernel/kernel.sqlite")).unwrap();
    db.execute_batch(
        "UPDATE evidence_meta SET created_commit_seq=
             (SELECT created_commit_seq FROM evidence_meta WHERE evidence_id='theirs')
         WHERE evidence_id='ours';
         UPDATE observations SET evidence_id='other' WHERE evidence_id='unit';
         PRAGMA foreign_keys=OFF;
         UPDATE observations SET object_id='srcdesc:elsewhere' WHERE evidence_id='renamed';
         INSERT INTO scopes SELECT '','blank',domain_id,created_commit_seq,NULL,NULL,sensitivity_class
             FROM scopes WHERE scope_id='ours';
         INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
             SELECT '',ordinal,dimension,operator,exact_value FROM scope_term WHERE scope_id='ours';",
    )
    .unwrap();
    assert_eq!(fixture.holder("ours"), None);
    // The scope with a blank id is no scope of a descriptor that has none.
    assert_eq!(fixture.holder("unscoped"), None);
    let moved = store.evidence_holder("other");
    assert_eq!(moved, Err(KernelError::CorruptCanonicalRow));
    // A descriptor that stands under an object id which its own identity does not encode is no writer's word.
    let renamed = store.evidence_holder("renamed");
    assert_eq!(renamed, Err(KernelError::CorruptCanonicalRow));

    // A project that holds none of these bytes is refused nothing for the damage. Each refused row names no holder, so
    // where it alone is live its class is read by that project as by every one.
    let neither = ProjectScope::new(&"f".repeat(64)).unwrap();
    let handle = ArtifactHandle {
        digest: format!("{:x}", Sha256::digest(TEXT)),
        evidence_id: "other".to_owned(),
    };
    for refused in ["other", "renamed"] {
        db.execute(
            "UPDATE evidence_meta SET invalidated_commit_seq=
                 CASE WHEN evidence_id<>?1 THEN (SELECT MAX(commit_seq)+1 FROM commit_log) END",
            [refused],
        )
        .unwrap();
        let facts = store.artifact_egress_facts_for(&neither, &handle, ArtifactDestination::Local);
        let class = Some((Sensitivity::Sensitive, ProviderEgress::LocalOnly));
        assert_eq!(facts.unwrap().stored_class, class, "{refused}");
    }

    // Nor does an ingest settle one of them by what is left of it, the key of either copy of a commit, a commit that is
    // gone, or a descriptor that is not its own: it governs a project's next reference. A publication that names such a
    // row beside the damaged descriptor commits.
    db.execute_batch(
        "UPDATE evidence_meta SET invalidated_commit_seq=NULL;
         UPDATE evidence_meta SET created_commit_seq=9999 WHERE evidence_id='theirs'",
    )
    .unwrap();
    for (index, damaged) in ["ours", "theirs", "other", "renamed"].iter().enumerate() {
        let lay =
            "UPDATE evidence_meta SET sensitivity_class=iif(evidence_id=?1,'secret','normal')";
        db.execute(lay, [damaged]).unwrap();
        let project = ProjectScope::new(&format!("{index}").repeat(64)).unwrap();
        let next = format!("next-{index}");
        let key = format!("{}:artifact_ingest:{next}", project.digest());
        let ingested = store.ingest_artifact_held_by(request(&key, &next), &project);
        ingested.unwrap();
        let class = "SELECT sensitivity_class FROM evidence_meta WHERE evidence_id=?1";
        let class = |id: &str| -> String { db.query_row(class, [id], |row| row.get(0)).unwrap() };
        assert_eq!(class(&next), "secret", "{damaged}");
    }
    let beside = store.commit(intent("source-descriptor:beside"), |envelope| {
        describe(envelope, "renamed", "beside", Some("theirs"))
    });
    beside.unwrap();
}

/// A descriptor gives its row a holder at the commit's end, whatever stood while the commit was at work. A row of an
/// earlier commit that is described ahead of another project's new and stricter row takes nothing of it. Where two
/// projects' descriptors name one row, it is nobody's and keeps its class, in either order. A row that its writer named
/// no holder for, and that the same commit describes, has the class of its project's other row. It rejects a fold behind
/// each descriptor, and one that passes over the rows of its own commit.
#[test]
fn a_descriptor_folds_its_row_by_the_holder_that_the_commit_leaves() {
    let stored = |fixture: &Fixture, id: &str| -> String {
        let db = Connection::open(fixture.dir.path().join("kernel/kernel.sqlite")).unwrap();
        let sql = "SELECT sensitivity_class FROM evidence_meta WHERE evidence_id=?1";
        db.query_row(sql, [id], |row| row.get(0)).unwrap()
    };
    let classed = |key: &str, id: &str, class| ArtifactIngestRequest {
        asserted_sensitivity: class,
        ..request(key, id)
    };
    let batch = |fixture: &Fixture,
                 brings: Vec<(&str, Option<&str>, Sensitivity)>,
                 describes: &[(&str, &str)]| {
        let brings = brings.into_iter().map(|(id, holder, class)| {
            let holder = holder.map(|holder| ProjectScope::new(holder).unwrap());
            (classed(&format!("source-evidence:{id}"), id, class), holder)
        });
        let committed = fixture.store.ingest_exact_artifacts_held_with(
            intent("source-descriptor:batch"),
            brings.collect(),
            None,
            &mut None,
            |envelope, _: &[ArtifactHandle]| {
                for (id, scope) in describes {
                    describe(envelope, id, &format!("{id}-{scope}"), Some(scope))?;
                }
                Ok(String::new())
            },
        );
        committed.unwrap();
    };
    let retained = |fixture: &Fixture| {
        let alone = request("source-evidence:retained", "retained");
        fixture.store.ingest_artifact(alone).unwrap();
        assert_eq!(stored(fixture, "retained"), "sensitive");
    };

    let fixture = Fixture::open();
    retained(&fixture);
    batch(
        &fixture,
        vec![("new", Some(fixture.theirs.as_str()), Sensitivity::Secret)],
        &[("retained", "ours"), ("new", "theirs")],
    );
    assert_eq!(fixture.holder("retained"), Some(fixture.ours.clone()));
    assert_eq!(stored(&fixture, "retained"), "sensitive");
    assert_eq!(stored(&fixture, "new"), "secret");

    for (scopes, class) in [
        (vec!["ours", "theirs"], "sensitive"),
        (vec!["theirs", "ours"], "sensitive"),
        (vec!["ours"], "secret"),
    ] {
        let fixture = Fixture::open();
        retained(&fixture);
        let ours = ProjectScope::new(&fixture.ours).unwrap();
        let key = format!("{}:artifact_ingest:strict", fixture.ours);
        let strict = classed(&key, "strict", Sensitivity::Secret);
        let held = fixture.store.ingest_artifact_held_by(strict, &ours);
        held.unwrap();
        let described = Vec::from_iter(scopes.iter().map(|scope| ("retained", *scope)));
        batch(&fixture, vec![], &described);
        assert_eq!(fixture.holder("retained").is_some(), scopes.len() == 1);
        assert_eq!(stored(&fixture, "retained"), class, "{scopes:?}");
    }

    let fixture = Fixture::open();
    batch(
        &fixture,
        vec![
            ("unnamed", None, Sensitivity::Normal),
            ("named", Some(fixture.ours.as_str()), Sensitivity::Secret),
        ],
        &[("unnamed", "ours"), ("named", "ours")],
    );
    assert_eq!(fixture.holder("unnamed"), Some(fixture.ours.clone()));
    assert_eq!(stored(&fixture, "unnamed"), "secret");
}

/// Rows of one batch are read for no project until its descriptors stand, so the batch folds them by the holders that
/// its writer named: the two of one project share the strictest class of the two on each axis, whichever comes first,
/// and the other project's row between them shares it with neither. A later ingest of the other project folds its own row of
/// the batch, which its descriptor alone names. It rejects a fold that asks the store alone for the holder of a row of its
/// batch: that one counts for each and is written by none. It rejects one that asks a standing row's key alone, too.
#[test]
fn a_batch_folds_its_own_rows_by_the_holders_its_writer_named() {
    use ProviderEgress::{LocalOnly, RemoteAllowed};
    let fixture = Fixture::open();
    let [ours, theirs] =
        [&fixture.ours, &fixture.theirs].map(|digest| ProjectScope::new(digest).unwrap());
    let hers = ours.clone().with_entity("principal:hers");
    let declared = [
        ("one", &ours, "ours", Sensitivity::Secret, RemoteAllowed),
        (
            "two",
            &theirs,
            "theirs",
            Sensitivity::Sensitive,
            RemoteAllowed,
        ),
        ("three", &hers, "ours", Sensitivity::Sensitive, LocalOnly),
    ];
    let batch = declared.map(|(id, holder, _, sensitivity, egress)| {
        let request = ArtifactIngestRequest {
            asserted_sensitivity: sensitivity,
            provider_egress: egress,
            ..request(&format!("source-evidence:{id}"), id)
        };
        (request, Some(holder.clone()))
    });
    let committed = fixture.store.ingest_exact_artifacts_held_with(
        intent("source-descriptor:batch"),
        batch.to_vec(),
        None,
        &mut None,
        |envelope, handles: &[ArtifactHandle]| {
            for (handle, (id, _, scope, _, _)) in handles.iter().zip(&declared) {
                describe(envelope, &handle.evidence_id, id, Some(scope))?;
            }
            Ok(String::new())
        },
    );
    committed.unwrap();
    let db = Connection::open(fixture.dir.path().join("kernel/kernel.sqlite")).unwrap();
    let holds = |ids: &[&str], sensitivity: &str, egress: &str| {
        for id in ids {
            let class: (String, String) = db
                .query_row(
                    "SELECT sensitivity_class,provider_egress_class FROM evidence_meta WHERE evidence_id=?1",
                    [id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .unwrap();
            assert_eq!(class, (sensitivity.to_owned(), egress.to_owned()), "{id}");
        }
    };
    holds(&["one", "three"], "secret", "local_only");
    holds(&["two"], "sensitive", "remote_allowed");
    // Each is born at its class but the first, which the third tightened.
    let told = "SELECT COUNT(*) FROM change_event WHERE change_kind='classify'";
    assert_eq!(db.query_row(told, [], |row| row.get(0)), Ok(1));
    // With no provenance its `Normal` is stored as `Sensitive`, beside the `LocalOnly` that it declares.
    let late = format!("{}:artifact_ingest:late", fixture.theirs);
    let late = (fixture.store).ingest_artifact_held_by(request(&late, "late"), &theirs);
    late.unwrap();
    holds(&["one", "three"], "secret", "local_only");
    holds(&["two", "late"], "sensitive", "local_only");
}

/// A held batch that meets a full device at a commit names it as a single ingest does, and is stored when it is sent
/// again. Rejects a batch that names what refused the bytes alone, or the reservation and not what is owed ahead of it.
#[test]
fn a_held_batch_names_a_full_device_under_each_of_its_commits() {
    // SAFETY: this test binary registers, unregisters and frees no VFS, so SQLite's own VFSes stand under the built-in
    // names for the life of each test process.
    unsafe { install_log_sync_faults() }
    for at in [
        "an owed removal",
        "the reservation",
        "the batch",
        "a batch of no request",
    ] {
        let behind_the_reservation = at == "the batch";
        let no_request = at == "a batch of no request";
        let fixture = Fixture::open();
        let ours = ProjectScope::new(&fixture.ours).unwrap();
        if at == "an owed removal" {
            // An ingest whose cleanup is refused as well leaves its reservation to the next write of the store.
            let steps = [
                ArtifactStorageStep::PublishSync,
                ArtifactStorageStep::CleanupCommit,
            ];
            let full = rustix::io::Errno::NOSPC.raw_os_error();
            for errno in [Some(full), None] {
                for step in steps {
                    fixture.store.on_storage_step_for_test(step, move || errno);
                }
                if errno.is_some() {
                    let refused = fixture.store.ingest_artifact(request("owed", "owed"));
                    refused.unwrap_err();
                }
            }
            assert_eq!(fixture.counts()[3], 1);
        }
        let ingest = |fault: &mut Option<LogSyncFault>, arm: &dyn Fn() -> Option<LogSyncFault>| {
            let held = (request("source-evidence:unit", "held"), Some(ours.clone()));
            let batch = if no_request { Vec::new() } else { vec![held] };
            let mut refused = None;
            let ingested = fixture.store.ingest_exact_artifacts_held_with(
                intent("source-descriptor:unit"),
                batch,
                None,
                &mut refused,
                |envelope, _| {
                    if behind_the_reservation {
                        *fault = arm();
                    }
                    describe(envelope, "held", "held", Some("ours"))
                },
            );
            (ingested.map(drop), refused)
        };
        if no_request {
            let alone = request("source-evidence:unit", "held");
            fixture.store.ingest_artifact(alone).unwrap();
        }
        let kernel = fixture.dir.path().join("kernel");
        let arm = || Some(fail_log_writes(&kernel, usize::MAX));
        let standing = fixture.counts();
        let mut fault = if behind_the_reservation { None } else { arm() };
        let refused = ingest(&mut fault, &arm);
        assert!(fault.expect("an armed fault").failed() > 0);
        let full = Some(ArtifactErrorKind::StorageExhausted);
        assert_eq!(refused, (Err(KernelError::Io), full), "{at}");
        assert_eq!(fixture.counts()[..3], standing[..3]);

        assert_eq!(ingest(&mut None, &|| None), (Ok(()), None));
        assert_eq!(fixture.holder("held"), Some(fixture.ours.clone()));
    }
}

/// A descriptor whose commit is gone can have named another project, so its row is nobody's beside a descriptor that can
/// be read. It rejects a read that passes over the descriptor it cannot place.
#[test]
fn a_descriptor_whose_commit_is_missing_names_nobody() {
    let fixture = Fixture::open();
    let retained = request("source-evidence:unit", "unit");
    fixture.store.ingest_artifact(retained).unwrap();
    let mut published = Vec::new();
    for id in ["first", "second"] {
        let described =
            fixture
                .store
                .commit(intent(&format!("source-descriptor:{id}")), |envelope| {
                    published.push(describe(envelope, "unit", id, Some("ours"))?);
                    Ok(String::new())
                });
        described.unwrap();
    }
    assert_eq!(fixture.holder("unit"), Some(fixture.ours.clone()));
    let db = Connection::open(fixture.dir.path().join("kernel/kernel.sqlite")).unwrap();
    db.pragma_update(None, "foreign_keys", "OFF").unwrap();
    let lay = "UPDATE observations SET created_commit_seq=9999 WHERE object_id=?1";
    assert_eq!(db.execute(lay, [&published[1]]), Ok(1));
    assert_eq!(fixture.holder("unit"), None);
}

/// Each row is a message with its commit's key, the scopes of its source descriptors and those of the decisions that cited
/// it, the first by its own row and the next by an event. All of these have ended, the descriptors with the delete of their
/// session where the row says so, and the last decision is erased. An erase for `ours` may end the message, leaves it as
/// nobody's or does not name it, by its holder alone. A pass ends it where a decision of its holder's project cited it or
/// the delete was of that project's session. Rejects either one where it goes by any descriptor, by descriptors alone, by
/// the citing decision's scope, by a part of a project's name or by any delete.
#[test]
fn an_ended_citation_ends_what_the_citing_project_holds() {
    let fixture = Fixture::open();
    let store = &fixture.store;
    let [ours, theirs] = [&fixture.ours, &fixture.theirs].map(|it| format!("{it}:upload"));
    let project = ProjectScope::new(&fixture.ours).unwrap();
    let (may_end, nobodys, alone) = (Some(true), Some(false), "source-evidence:unit");
    let (replaced, deleted) = ("replaced", "source-session-retire");
    type Row<'a> = (
        &'a str,
        &'a [&'a str],
        &'a str,
        &'a [&'a str],
        Option<bool>,
        bool,
    );
    let rows: [Row<'_>; 13] = [
        (&ours, &[], replaced, &["ours"], may_end, true),
        (&theirs, &[], replaced, &["theirs", "ours"], None, true),
        (&theirs, &[], replaced, &["ours", "theirs"], None, true),
        (&theirs, &[], replaced, &["ours", "ours"], None, false),
        (&ours, &[], replaced, &["longer"], may_end, false),
        (&ours, &["theirs"], deleted, &["theirs"], may_end, false),
        (&theirs, &["ours"], replaced, &["ours"], None, false),
        (&theirs, &[], replaced, &["either"], None, false),
        (alone, &["ours"], replaced, &["ours"], may_end, true),
        (alone, &["ours"], replaced, &["theirs"], may_end, false),
        (alone, &["ours"], deleted, &["theirs"], may_end, true),
        (
            alone,
            &["ours", "theirs"],
            deleted,
            &["ours"],
            nobodys,
            false,
        ),
        (alone, &[], replaced, &["ours"], nobodys, false),
    ];
    for (at, (key, scopes, end, citing, erase, pass)) in rows.into_iter().enumerate() {
        let (id, key) = (format!("said-{at}"), format!("{key}-{at}"));
        let message = ArtifactIngestRequest {
            retention_class: kernel::HARNESS_CAPTURE_RETENTION_CLASS.to_owned(),
            retain_until: Some(i64::MAX),
            ..request(&key, &id)
        };
        store.ingest_artifact(message).unwrap();
        let mut ended = Vec::new();
        let cited = store.commit(intent(&format!("source-descriptor:{at}")), |envelope| {
            for scope in scopes {
                let of = format!("{id}-{scope}");
                ended.push(describe(envelope, &id, &of, Some(scope))?);
            }
            for (by, citing) in citing.iter().enumerate() {
                let object = format!("note-{at}-{by}");
                envelope.insert_decision(DecisionSpec {
                    evidence_id: (by == 0).then(|| id.clone()),
                    ..decision(&object, Some(citing), Sensitivity::Normal)
                })?;
                if by > 0 {
                    let event = DecisionEventSpec {
                        event_kind: "support".to_owned(),
                        payload: DecisionEventPayload {
                            summary: "cited".to_owned(),
                        },
                        evidence_id: Some(id.clone()),
                        recorded_at: 1,
                    };
                    envelope.append_decision_event(&format!("decision-{object}"), event)?;
                }
            }
            Ok(String::new())
        });
        cited.unwrap();
        let retired = store.commit(intent(&format!("{end}:{at}")), |envelope| {
            for by in 0..citing.len() {
                envelope.retire_decision(&format!("note-{at}-{by}"))?;
            }
            for descriptor in &ended {
                envelope.retire_observation(descriptor)?;
            }
            Ok(String::new())
        });
        retired.unwrap();
        let soon = Instant::now() + Duration::from_secs(20);
        let (_, (erased, passed)) = store
            .preview(soon, |read| {
                let last = format!("note-{at}-{}", citing.len() - 1);
                let erased = read.uncited_captures_of_decision(&last, &project)?;
                let passed = read.captures_past_their_last_citation(0, NonZeroUsize::MAX)?;
                Ok((erased, passed))
            })
            .unwrap();
        let erased = erased.first().map(|(_, standing)| standing.retirable);
        let passed = passed.contains(&format!("object-{id}"));
        assert_eq!((erased, passed), (erase, pass), "row {at}");
    }
}
