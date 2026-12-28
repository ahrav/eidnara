//! The holder of an evidence row at the Kernel's own surface (issue #2142): what a held ingest is refused for, and which
//! of the rows that a store can hold name a project. `daemon/tests/evidence_holder.rs` holds the production writers.

use std::os::unix::ffi::OsStrExt as _;

use kernel::source_identity::Occurrence;
use kernel::{
    ArtifactErrorKind, ArtifactHandle, ArtifactIngestRequest, ArtifactStorageStep, CommitIntent,
    DomainSpec, Envelope, KernelError, KernelStore, ObservationPayload, ObservationSpec,
    ProjectScope, ProviderEgress, ScopeSpec, ScopeTermSpec, Sensitivity, SourceDescriptorPolicy,
    SourceDescriptorRequest,
};
use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};
use storage::log_sync_fault::{LogSyncFault, fail_log_writes, install_log_sync_faults};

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
    for key in [their_key.as_str(), "source-evidence:unit"] {
        let refused = store.ingest_artifact_held_by(request(key, "held"), &ours);
        assert_eq!(
            refused.unwrap_err().kind(),
            ArtifactErrorKind::ReferenceCommit
        );
        let refused = store.ingest_exact_artifact_held_by(request(key, "held"), &ours);
        assert_eq!(
            refused.unwrap_err().kind(),
            ArtifactErrorKind::ReferenceCommit
        );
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

    // The refused key is free: its own project's ingest takes it, and an earlier build's repeats under one receipt with it.
    let theirs = ProjectScope::new(&fixture.theirs).unwrap();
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

/// Rejects a key read by its length or its case, any observation of the evidence read as a descriptor, a route's descriptor or the first of two read as the publisher's, a
/// principal's term read as a project, and a holder that ends with its descriptor.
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
        ("alone", ours.to_owned(), &None),
        ("behind", format!("source-evidence:{ours}:upload"), &None),
    ] {
        store.ingest_artifact(request(&key, id)).unwrap();
        assert_eq!(&fixture.holder(id), holder, "{id}");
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
    let cases: [(&str, Cited<'_>, &Option<String>); 11] = [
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

/// A held batch that meets a full device at a commit names it as a single ingest does, and is stored when it is sent
/// again. Rejects a batch that names what refused the bytes alone, or the reservation and not what is owed ahead of it.
#[test]
fn a_held_batch_names_a_full_device_under_each_of_its_commits() {
    // SAFETY: this test binary registers, unregisters and frees no VFS, so SQLite's own VFSes stand under the built-in
    // names for the life of each test process.
    unsafe { install_log_sync_faults() }
    for at in ["an owed removal", "the reservation", "the batch"] {
        let behind_the_reservation = at == "the batch";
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
            let batch = vec![(request("source-evidence:unit", "held"), Some(ours.clone()))];
            let mut refused = None;
            let ingested = fixture.store.ingest_exact_artifacts_held_with(
                intent("source-descriptor:unit"),
                batch,
                None,
                &mut refused,
                |envelope, handles| {
                    if behind_the_reservation {
                        *fault = arm();
                    }
                    describe(envelope, &handles[0].evidence_id, "held", Some("ours"))
                },
            );
            (ingested.map(drop), refused)
        };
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
