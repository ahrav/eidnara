#![cfg(feature = "test-support")]

use std::time::{Duration, Instant};
use std::{cell::Cell, fs};

use kernel::{
    AdmissionEvent, AdmissionRequest, ArtifactDeletionIdentity, ArtifactDeletionKind,
    ArtifactDeletionRequest, ArtifactIngestRequest, CommitIntent, CommitReceipt,
    DecisionAttribution, DecisionEventPayload, DecisionEventSpec, DecisionPayload, DecisionSpec,
    DependentObservationQuery, DomainSpec, EventKind, KernelError, KernelStore,
    ObservationDependencySpec, ObservationPayload, ObservationSpec, ProviderEgress,
    RemediationTarget, RepositoryProvenance, Sensitivity, SourceClass, TaintClass,
};
use rusqlite::{Connection, OpenFlags};

const SECRET: &str = "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678";

fn intent(key: &str, digest: char) -> CommitIntent {
    CommitIntent {
        producer: "kernel-slice-test".to_string(),
        operation_key: key.to_string(),
        request_digest: digest.to_string().repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn domain() -> DomainSpec {
    DomainSpec {
        domain_id: "domain".to_string(),
        object_id: "domain-object".to_string(),
        name: "fixture".to_string(),
        source_kind: "fixture".to_string(),
        source_id: "domain".to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    }
}

fn decision(index: i64) -> DecisionSpec {
    DecisionSpec {
        decision_id: format!("decision-{index}"),
        object_id: format!("decision-object-{index}"),
        domain_id: "domain".to_string(),
        proposition_id: None,
        scope_id: None,
        anchor_id: None,
        evidence_id: None,
        decision_kind: "architecture".to_string(),
        payload: DecisionPayload {
            summary: format!("decision {index}"),
            rationale: format!("because {index}"),
        },
        source_kind: "fixture".to_string(),
        source_id: "decision".to_string(),
        source_revision: index,
        sensitivity: Sensitivity::Normal,
    }
}

fn observation(index: i64, dependency_object_id: &str) -> ObservationSpec {
    ObservationSpec {
        observation_id: format!("observation-{index}"),
        object_id: format!("observation-object-{index}"),
        domain_id: "domain".to_string(),
        proposition_id: None,
        scope_id: None,
        anchor_id: None,
        evidence_id: None,
        observation_kind: "implementation".to_string(),
        payload: ObservationPayload {
            summary: format!("observed {index}"),
            classification: "implemented".to_string(),
            detail: None,
        },
        observed_at: index,
        dependencies: vec![ObservationDependencySpec {
            dependency_object_id: dependency_object_id.to_string(),
            dependency_kind: "implements".to_string(),
            dependency_payload: None,
        }],
        source_kind: "fixture".to_string(),
        source_id: "observation".to_string(),
        source_revision: index,
        sensitivity: Sensitivity::Normal,
    }
}

/// The query for fixture observations, which are written under source kind
/// `fixture` in domain `domain` with no scope.
fn fixture_dependents<'a>(
    dependency_object_id: &'a str,
    dependency_kind: &'a str,
    observation_kind: &'a str,
) -> DependentObservationQuery<'a> {
    DependentObservationQuery {
        dependency_object_id,
        dependency_kind,
        observation_kind,
        source_kind: "fixture",
        domain_id: "domain",
        scope_id: None,
    }
}

fn inspect_i64(root: &std::path::Path, sql: &str) -> i64 {
    let connection =
        Connection::open_with_flags(root.join("kernel.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    connection.query_row(sql, [], |row| row.get(0)).unwrap()
}

fn family_bytes(root: &std::path::Path) -> Vec<u8> {
    let base = root.join("kernel.sqlite");
    [
        base.clone(),
        std::path::PathBuf::from(format!("{}-wal", base.display())),
    ]
    .into_iter()
    .filter_map(|path| fs::read(path).ok())
    .flatten()
    .collect()
}

fn seed_domain(store: &KernelStore) {
    store
        .commit(intent("domain", '0'), |envelope| {
            envelope.insert_domain(domain())?;
            Ok(String::new())
        })
        .unwrap();
}

/// The decision target of a text remediation overwrites the stored payload of a live and of a retired row and no other
/// column, and adds one change event for each row it changed: a repeat adds none. An object that is no decision is
/// refused.
#[test]
fn a_decisions_text_is_overwritten_once_and_its_row_kept() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let insert = store.commit(intent("insert", 'a'), |envelope| {
        envelope.insert_domain(domain())?;
        envelope.insert_decision(decision(1))?;
        Ok(String::new())
    });
    insert.unwrap();
    let correct = store.commit(intent("correct", 'b'), |envelope| {
        envelope.supersede_decision("decision-object-1", decision(2))?;
        Ok(String::new())
    });
    correct.unwrap();
    let list = |sql: &str| -> Vec<String> {
        let store = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        let mut statement = store.prepare(sql).unwrap();
        let rows = statement.query_map([], |row| row.get(0)).unwrap();
        rows.map(Result::unwrap).collect()
    };
    let others =
        "SELECT json_array(decision_id,object_id,proposition_id,scope_id,anchor_id,evidence_id,decision_kind,created_commit_seq,
                         invalidated_commit_seq,superseded_by,sensitivity_class) FROM decisions";
    let before = list(others);
    let erase =
        |key: &str, object_id: &str| remediate(&store, key, &[object_id, "decision-object-2"]);
    let refused = erase("no-decision", "domain-object");
    assert_eq!(refused, Err(KernelError::InvalidInput));
    let first = erase("erase", "decision-object-1").unwrap().commit_seq;
    erase("again", "decision-object-1").unwrap();

    assert_eq!(
        list("SELECT CAST(decision_payload AS TEXT) FROM decisions"),
        [r#"{"summary":"[redacted:operator]","rationale":""}"#; 2]
    );
    assert_eq!(list(others), before);
    let events = "SELECT json_array(commit_seq,object_id,json_extract(CAST(payload AS TEXT),'$.audit.operator_id'),
                         json_extract(CAST(payload AS TEXT),'$.audit.remediated_at'))
                  FROM change_event WHERE change_kind='operator_remediation' ORDER BY ordinal";
    let event = |index: i64| format!(r#"[{first},"decision-object-{index}","operator-1",42]"#);
    assert_eq!(list(events), [event(1), event(2)]);

    let raw = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    raw.execute_batch("PRAGMA foreign_keys=OFF; DELETE FROM decisions;")
        .unwrap();
    let without_a_row = erase("no-row", "decision-object-1");
    assert_eq!(without_a_row, Err(KernelError::NotFound));
}

/// Remediates the text of each decision of `object_ids` in one commit under `key`.
fn remediate(
    store: &KernelStore,
    key: &str,
    object_ids: &[&str],
) -> Result<CommitReceipt, KernelError> {
    store.commit(intent(key, 'e'), |envelope| {
        for object_id in object_ids {
            let object_id = object_id.to_string();
            let target = RemediationTarget::DecisionPayload { object_id };
            envelope.remediate_text(target, "operator-1", 42)?;
        }
        Ok(String::new())
    })
}

/// A producer of the daemon that sends a commit again gets its receipt, also where the text that the commit wrote was
/// remediated since: the Kernel's own look-up does not ask.
#[test]
fn a_commit_of_a_daemon_producer_replays_behind_a_remediation() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let captured = || CommitIntent {
        producer: "memory_capture".to_string(),
        ..intent("capture", 'a')
    };
    let first = store.commit(captured(), |envelope| {
        envelope.insert_decision(decision(1))?;
        Ok("captured".to_string())
    });
    let commit_seq = first.unwrap().commit_seq;
    remediate(&store, "erase", &["decision-object-1"]).unwrap();

    let replay = CommitReceipt {
        commit_seq,
        result: "captured".to_string(),
        replayed: true,
    };
    let again = store.commit(captured(), |_| panic!("the operation ran again"));
    assert_eq!(again.as_ref(), Ok(&replay));
    let deadline = Instant::now() + Duration::from_secs(5);
    let looked_up = store.preview(deadline, |preview| preview.stored_receipt(captured()));
    assert_eq!(looked_up.unwrap().1, Some(replay));
}

/// The read answers for a commit that inserted a decision, or corrected another into it, whose text a later commit
/// overwrote, and for no other commit.
#[test]
fn a_commit_wrote_a_remediated_decision_where_a_later_one_overwrote_its_text() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let insert = |key: &str, spec: DecisionSpec| {
        let inserted = store.commit(intent(key, 'a'), |envelope| {
            envelope.insert_decision(spec)?;
            Ok(String::new())
        });
        inserted.unwrap()
    };
    let with_its_domain = store.commit(intent("domain", 'a'), |envelope| {
        envelope.insert_domain(domain())?;
        envelope.insert_decision(decision(1))?;
        Ok(String::new())
    });
    let with_its_domain = with_its_domain.unwrap();
    let alone = insert("alone", decision(2));
    let overwritten = insert("overwritten", decision(3));
    let retired = store.commit(intent("retire", 'a'), |envelope| {
        envelope.retire_decision("decision-object-3")?;
        Ok(String::new())
    });
    let retired = retired.unwrap();
    let marker = DecisionPayload {
        summary: "[redacted:operator]".to_string(),
        rationale: String::new(),
    };
    let of_the_marker = DecisionSpec {
        payload: marker,
        ..decision(4)
    };
    let held_the_marker = insert("marker", of_the_marker);
    let folded = insert("folded", decision(5));
    insert("folded-later", decision(0));
    let survivor = insert("survivor", decision(6));
    let fold = |key: &str, object_id: &str| {
        let receipt = store.commit(intent(key, 'a'), |envelope| {
            envelope.supersede_decision(object_id, decision(6))?;
            Ok(String::new())
        });
        receipt.unwrap()
    };
    let folded_ahead = fold("fold", "decision-object-5");
    let retired_only = insert("retired-only", decision(7));
    let retirement = store.commit(intent("retire-only", 'a'), |envelope| {
        envelope.retire_decision("decision-object-7")?;
        Ok(String::new())
    });
    retirement.unwrap();
    let erased = [
        "decision-object-3",
        "decision-object-4",
        "decision-object-6",
    ];
    let remediation = remediate(&store, "erase", &erased).unwrap();
    let folded_behind = fold("fold-behind", "decision-object-0");
    let renamed = store.commit(intent("rename", 'a'), |envelope| {
        let object_id = "domain-object".to_string();
        let target = RemediationTarget::CanonicalDomainName { object_id };
        envelope.remediate_text(target, "operator-1", 42)?;
        Ok(String::new())
    });
    renamed.unwrap();

    // A marked key is refused under the digest of its commit and under another one.
    let expected = [
        ("domain", 'a', with_its_domain, false),
        ("alone", 'a', alone, false),
        ("overwritten", 'a', overwritten, true),
        ("retire", 'a', retired, false),
        ("retired-only", 'a', retired_only, false),
        ("marker", 'a', held_the_marker, false),
        ("folded", 'a', folded, false),
        ("survivor", 'a', survivor, true),
        ("fold", 'a', folded_ahead, true),
        ("fold-behind", 'a', folded_behind, false),
        ("erase", 'e', remediation, false),
    ];
    for (key, digest, receipt, marked) in expected {
        let look_up = |digest: char| {
            let deadline = Instant::now() + Duration::from_secs(5);
            let sent = intent(key, digest);
            let read = store.preview(deadline, |preview| {
                preview.stored_receipt_unless_remediated(sent)
            });
            read.map(|(_, receipt)| receipt)
        };
        let replay = CommitReceipt {
            replayed: true,
            ..receipt
        };
        let answer = if marked {
            Err(KernelError::Conflict)
        } else {
            Ok(Some(replay))
        };
        assert_eq!(look_up(digest), answer, "{key}");
        assert_eq!(look_up('9'), Err(KernelError::Conflict), "{key}");
    }
}

/// The scope `id` with an exact term for each of `terms`, a dimension and its value.
fn scope_of(id: &str, terms: &[(&str, &str)]) -> kernel::ScopeSpec {
    let terms = terms
        .iter()
        .map(|(dimension, value)| kernel::ScopeTermSpec {
            dimension: (*dimension).to_string(),
            operator: "exact".to_string(),
            exact_value: Some((*value).to_string()),
            ..Default::default()
        });
    kernel::ScopeSpec {
        terms: terms.collect(),
        ..branch_scope(id)
    }
}

/// A store with one decision for each of `domains` under a project's own scope, all of one commit.
fn project_store(
    root: &std::path::Path,
    domains: &[String],
) -> (KernelStore, kernel::ProjectScope) {
    let store = KernelStore::open(root).unwrap();
    let digest = "7".repeat(64);
    let write = store.commit(intent("project", 'a'), |envelope| {
        envelope.insert_domain(domain())?;
        envelope.insert_scope(scope_of("scope-own", &[("project", &digest)]))?;
        for (at, domain_id) in domains.iter().enumerate() {
            if domain_id != "domain" {
                envelope.insert_domain(DomainSpec {
                    domain_id: domain_id.clone(),
                    object_id: format!("domain-object-{at}"),
                    name: format!("name-{at}"),
                    ..domain()
                })?;
            }
            envelope.insert_decision(DecisionSpec {
                domain_id: domain_id.clone(),
                scope_id: Some("scope-own".to_string()),
                ..decision(at as i64)
            })?;
        }
        Ok(String::new())
    });
    write.unwrap();
    (store, kernel::ProjectScope::new(&digest).unwrap())
}

/// One batch of the project's decisions: how many it took, or the error that rolled it back.
fn batch(
    store: &KernelStore,
    project: &kernel::ProjectScope,
    key: &str,
) -> Result<usize, KernelError> {
    let taken = Cell::new(0);
    let commit = store.commit(intent(key, 'b'), |envelope| {
        taken.set(envelope.remediate_project(project, "operator-1", 42)?);
        Ok(String::new())
    });
    commit.map(|_| taken.get())
}

/// The live decisions of the domain `domain` that the project holds, and those of them that one principal keeps.
fn count_of(
    store: &KernelStore,
    project: &kernel::ProjectScope,
) -> Result<(i64, i64), KernelError> {
    count_under(store, kernel::ProjectScopes::All(project))
}

/// The live decisions of the domain `domain` under `scopes`, and those of them that one principal keeps.
fn count_under(
    store: &KernelStore,
    scopes: kernel::ProjectScopes<'_>,
) -> Result<(i64, i64), KernelError> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let read = store.preview(deadline, |preview| {
        preview.count_project_decisions(scopes, "domain")
    });
    read.map(|(_, count)| (count.live, count.kept_for_one_principal))
}

/// A row that one of its two tables holds as retired and the other as live ends the batch with an error, where a batch
/// that counted it as taken would be followed by another for ever. The count of the project refuses it too, whichever
/// table holds it as retired.
#[test]
fn a_project_batch_refuses_a_row_whose_tables_disagree() {
    for table in ["object_registry", "decisions"] {
        let directory = tempfile::tempdir().unwrap();
        let (store, project) = project_store(directory.path(), &["domain".to_string()]);
        assert_eq!(count_of(&store, &project), Ok((1, 0)));
        let raw = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        raw.execute_batch(&format!(
            "PRAGMA foreign_keys=OFF; UPDATE {table} SET invalidated_commit_seq=created_commit_seq+1
             WHERE object_id='decision-object-0'"
        ))
        .unwrap();
        let torn = Err(KernelError::CorruptCanonicalRow);
        assert_eq!(count_of(&store, &project), torn, "{table}");
        let torn = batch(&store, &project, "torn");
        assert_eq!(torn, Err(KernelError::CorruptCanonicalRow), "{table}");
    }
}

/// A scope whose terms name two projects, which no writer stores, makes neither the owner of its rows: no batch takes
/// them, and the count of the project, which read them ahead of the damage, answers no number.
#[test]
fn a_project_batch_refuses_a_scope_that_names_another_project_too() {
    let directory = tempfile::tempdir().unwrap();
    let (store, project) = project_store(directory.path(), &["domain".to_string()]);
    assert_eq!(count_of(&store, &project), Ok((1, 0)));
    let raw = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    raw.execute_batch(
        "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
         VALUES('scope-own',1,'project','exact','another')",
    )
    .unwrap();
    let damaged = batch(&store, &project, "damaged");
    assert_eq!(damaged, Err(KernelError::CorruptCanonicalRow));
    let refused = count_of(&store, &project);
    assert_eq!(refused, Err(KernelError::CorruptCanonicalRow));
    let kept =
        "SELECT COUNT(*) FROM decisions WHERE CAST(decision_payload AS TEXT) LIKE '%because 0%'";
    assert_eq!(inspect_i64(directory.path(), kept), 1);
}

/// A reader is counted the decisions under the scopes that the caller names for it, each held to the terms of its writer. A
/// scope of another principal is not looked at, so no damage of it changes or fails the count of a reader who does not read
/// it. That reader's own count fails on the damage, whichever it is, as the count of everybody's does where the damaged
/// scope still holds the project's term.
///
/// Rejects a count that takes a principal's scope that lost its `entity` term for the project's own, one that passes over the
/// damaged scope of its own reader and answers a smaller number, and a check of a scope that is not the reader's.
#[test]
fn a_reader_is_counted_the_decisions_of_the_scopes_it_reads_and_told_of_no_other() {
    let directory = tempfile::tempdir().unwrap();
    let (store, project) = project_store(directory.path(), &["domain".to_string()]);
    let own = |id, term| scope_of(id, &[("project", project.digest()), ("entity", term)]);
    let hers = own("scope-hers", "principal:a");
    let write = store.commit(intent("hers", 'b'), |envelope| {
        envelope.insert_scope(hers.clone())?;
        envelope.insert_decision(DecisionSpec {
            scope_id: Some("scope-hers".to_string()),
            ..decision(1)
        })?;
        Ok(String::new())
    });
    write.unwrap();
    let shared = scope_of("scope-own", &[("project", project.digest())]);
    let none = [shared.clone()];
    let alice = [shared.clone(), hers];
    // Bob keeps nothing, so the store does not hold his scope.
    let bob = [shared, own("scope-his", "principal:b")];
    let count =
        |scopes: &[kernel::ScopeSpec]| count_under(&store, kernel::ProjectScopes::Of(scopes));
    assert_eq!(
        [&none[..], &alice, &bob].map(count),
        [Ok((1, 0)), Ok((2, 1)), Ok((1, 0))]
    );
    assert_eq!(count_of(&store, &project), Ok((2, 1)));
    let raw = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    let corrupt = Err(KernelError::CorruptCanonicalRow);
    for (damage, everybodys) in [
        (
            "DELETE FROM scope_term WHERE dimension='entity'",
            Ok((2, 0)),
        ),
        (
            "UPDATE scope_term SET operator='of-a-later-build' WHERE dimension='entity'",
            corrupt,
        ),
        (
            "UPDATE scope_term SET exact_value=NULL WHERE dimension='entity'",
            corrupt,
        ),
        (
            "UPDATE scope_term SET exact_value='principal:b' WHERE dimension='entity'",
            Ok((2, 1)),
        ),
        (
            "DELETE FROM scope_term WHERE scope_id='scope-hers'",
            Ok((1, 0)),
        ),
    ] {
        raw.execute_batch(damage).unwrap();
        assert_eq!([&none[..], &bob].map(count), [Ok((1, 0)); 2], "{damage}");
        assert_eq!(count(&alice), corrupt, "{damage}");
        assert_eq!(count_of(&store, &project), everybodys, "{damage}");
        raw.execute_batch(
            "DELETE FROM scope_term WHERE scope_id='scope-hers';
             INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
             SELECT 'scope-hers',0,'project','exact',exact_value FROM scope_term WHERE scope_id='scope-own';
             INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
             VALUES('scope-hers',1,'entity','exact','principal:a')",
        )
        .unwrap();
        assert_eq!(count(&alice), Ok((2, 1)), "{damage}");
    }
}

/// A project with no row left judges the call as one with rows does: a blank operator is refused, and a commit whose
/// caller drops that error is refused with it.
#[test]
fn a_project_batch_with_no_row_judges_its_arguments_and_the_envelope() {
    let directory = tempfile::tempdir().unwrap();
    let (store, project) = project_store(directory.path(), &[]);
    let commit = store.commit(intent("dropped", 'c'), |envelope| {
        for operator in [" ", "operator-1"] {
            let refused = envelope.remediate_project(&project, operator, 42);
            assert_eq!(refused, Err(KernelError::InvalidInput), "{operator:?}");
        }
        Ok(String::new())
    });
    assert_eq!(commit.unwrap_err(), KernelError::InvalidInput);
}

/// A batch writes each row's domain id twice into its commit, and a consumer reads whole commits of at most 64 MiB: a
/// batch of long ids ends ahead of that, and later ones take the rest.
#[test]
fn a_project_batch_is_bounded_by_the_bytes_of_its_changes() {
    let directory = tempfile::tempdir().unwrap();
    let domains: Vec<String> = (0..80)
        .map(|at| format!("{at}-{}", "long ".repeat(50_000)))
        .collect();
    let (store, project) = project_store(directory.path(), &domains);
    let taken = ["first", "second", "third"].map(|key| batch(&store, &project, key).unwrap());
    let widest = "SELECT MAX(bytes) FROM (SELECT SUM(LENGTH(payload)) AS bytes FROM change_event
                  WHERE commit_seq>1 GROUP BY commit_seq)";
    let widest = inspect_i64(directory.path(), widest);
    assert!(widest < 20 * 1024 * 1024, "{widest} bytes, {taken:?}");
    assert_eq!(taken.iter().sum::<usize>(), 80, "{taken:?}");
}

/// A prefix that the bound above it cannot be made of is refused, where the helper that makes the bound panics.
#[test]
fn a_key_prefix_that_has_no_bound_is_refused() {
    let directory = tempfile::tempdir().unwrap();
    let (store, _) = project_store(directory.path(), &[]);
    let newest = |prefix: &str| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let read = store.preview(deadline, |preview| {
            preview.newest_commit_under("kernel-slice-test", prefix)
        });
        read.map(|(_, newest)| newest)
    };
    for prefix in ["", "a\u{d7ff}", "a\u{10ffff}"] {
        let refused = newest(prefix);
        assert_eq!(refused, Err(KernelError::InvalidInput), "{prefix:?}");
    }
    assert_eq!((newest("pro"), newest("pro:")), (Ok(Some(1)), Ok(None)));
}

#[test]
fn inserts_slice_rows_atomically_and_replay_is_effect_free() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);

    let receipt = store
        .commit(intent("insert", '1'), |envelope| {
            let decision = envelope.insert_decision(decision(1))?;
            let observation = envelope.insert_observation(observation(1, "decision-object-1"))?;
            Ok(format!(
                "[{},{}]",
                decision.result_json(),
                observation.result_json()
            ))
        })
        .unwrap();
    assert_eq!(receipt.commit_seq, 2);
    assert_eq!(
        inspect_i64(directory.path(), "SELECT COUNT(*) FROM decisions"),
        1
    );
    assert_eq!(
        inspect_i64(directory.path(), "SELECT COUNT(*) FROM observations"),
        1
    );
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM observation_dependencies"
        ),
        1
    );
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM change_event WHERE commit_seq=2"
        ),
        2
    );
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM outbox WHERE commit_seq=2"
        ),
        2
    );

    let called = Cell::new(false);
    let replay = store
        .commit(intent("insert", '1'), |_| {
            called.set(true);
            Ok(String::new())
        })
        .unwrap();
    assert!(replay.replayed);
    assert!(!called.get());
    assert_eq!(replay.result, receipt.result);
    assert_eq!(
        inspect_i64(directory.path(), "SELECT COUNT(*) FROM decisions"),
        1
    );
}

#[test]
fn slice_payloads_redact_before_storage_and_missing_parents_are_typed() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let mut secret = decision(1);
    secret.payload.summary = format!("summary {SECRET}");
    store
        .commit(intent("secret", '2'), |envelope| {
            Ok(envelope.insert_decision(secret)?.result_json())
        })
        .unwrap();
    let mut secret_observation = observation(1, "decision-object-1");
    secret_observation.dependencies[0].dependency_payload = Some(format!("context {SECRET}"));
    store
        .commit(intent("secret-dependency", 'a'), |envelope| {
            Ok(envelope
                .insert_observation(secret_observation)?
                .result_json())
        })
        .unwrap();

    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    let payload: Vec<u8> = connection
        .query_row("SELECT decision_payload FROM decisions", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert!(
        !payload
            .windows(SECRET.len())
            .any(|window| window == SECRET.as_bytes())
    );
    assert!(String::from_utf8(payload).unwrap().contains("REDACTED"));
    assert!(
        !family_bytes(directory.path())
            .windows(SECRET.len())
            .any(|window| window == SECRET.as_bytes())
    );
    let field: String = connection
        .query_row(
            "SELECT field_name FROM durable_text_redactions
             WHERE owner_kind='decisions' AND owner_id='decision-1'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(field, "decision_payload.summary");
    let dependency_field: String = connection
        .query_row(
            "SELECT field_name FROM durable_text_redactions
             WHERE owner_kind='observations' AND owner_id='observation-1'
               AND field_name='dependencies.0.dependency_payload'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(dependency_field, "dependencies.0.dependency_payload");

    let missing_domain = store
        .commit(intent("missing-domain", '3'), |envelope| {
            let mut spec = decision(2);
            spec.domain_id = "missing".to_string();
            envelope.insert_decision(spec)?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(missing_domain, KernelError::NotFound);

    let missing_scope = store
        .commit(intent("missing-scope", '4'), |envelope| {
            let mut spec = decision(2);
            spec.scope_id = Some("missing".to_string());
            envelope.insert_decision(spec)?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(missing_scope, KernelError::NotFound);

    let missing_dependency = store
        .commit(intent("missing-dependency", '5'), |envelope| {
            envelope.insert_observation(observation(1, "missing"))?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(missing_dependency, KernelError::NotFound);
    let wrong_dependency_kind = store
        .commit(intent("non-decision-dependency", 'b'), |envelope| {
            envelope.insert_observation(observation(1, "domain-object"))?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(wrong_dependency_kind, KernelError::NotFound);

    let duplicate = store
        .commit(intent("duplicate-source", '6'), |envelope| {
            envelope.insert_decision(decision(1))?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(duplicate, KernelError::Conflict);
}

#[test]
fn events_allocate_per_decision_ordinals_replay_and_reject_dead_decisions() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("decisions", '5'), |envelope| {
            envelope.insert_decision(decision(1))?;
            envelope.insert_decision(decision(2))?;
            Ok(String::new())
        })
        .unwrap();

    let append = |key: &str, digest: char, decision_id: &str, summary: &str| {
        store
            .commit(intent(key, digest), |envelope| {
                Ok(envelope
                    .append_decision_event(
                        decision_id,
                        DecisionEventSpec {
                            event_kind: "status".to_string(),
                            payload: DecisionEventPayload {
                                summary: summary.to_string(),
                            },
                            evidence_id: None,
                            recorded_at: 10,
                        },
                    )?
                    .result_json())
            })
            .unwrap()
    };
    assert!(
        append("event-1", '6', "decision-1", "one")
            .result
            .contains("\"event_ordinal\":1")
    );
    assert!(
        append("event-2", '7', "decision-1", "two")
            .result
            .contains("\"event_ordinal\":2")
    );
    assert!(
        append("event-other", '8', "decision-2", "one")
            .result
            .contains("\"event_ordinal\":1")
    );
    let replay = append("event-1", '6', "decision-1", "ignored");
    assert!(replay.replayed);
    assert!(replay.result.contains("\"event_ordinal\":1"));
    assert_eq!(
        inspect_i64(directory.path(), "SELECT COUNT(*) FROM decision_events"),
        3
    );

    store
        .commit(intent("retire", '9'), |envelope| {
            Ok(envelope.retire_decision("decision-object-1")?.result_json())
        })
        .unwrap();
    let error = store
        .commit(intent("event-dead", 'a'), |envelope| {
            envelope.append_decision_event(
                "decision-1",
                DecisionEventSpec {
                    event_kind: "status".to_string(),
                    payload: DecisionEventPayload {
                        summary: "late".to_string(),
                    },
                    evidence_id: None,
                    recorded_at: 11,
                },
            )?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::NotFound);

    drop(store);
    let store = KernelStore::open(directory.path()).unwrap();
    let after_restart = store
        .commit(intent("event-after-restart", 'b'), |envelope| {
            Ok(envelope
                .append_decision_event(
                    "decision-2",
                    DecisionEventSpec {
                        event_kind: "status".to_string(),
                        payload: DecisionEventPayload {
                            summary: "after restart".to_string(),
                        },
                        evidence_id: None,
                        recorded_at: 12,
                    },
                )?
                .result_json())
        })
        .unwrap();
    assert!(after_restart.result.contains("\"event_ordinal\":2"));
}

#[test]
fn decision_event_preserves_valid_evidence_identifier() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let evidence_id = "evidence-id".to_string();
    let handle = store
        .ingest_artifact(ArtifactIngestRequest {
            intent: intent("evidence", '1'),
            payload: b"fixture evidence".to_vec(),
            evidence_id: evidence_id.clone(),
            object_id: "evidence-object".to_string(),
            object_kind: "evidence".to_string(),
            domain_id: "domain".to_string(),
            source_kind: "fixture".to_string(),
            source_id: "evidence".to_string(),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: Some(RepositoryProvenance {
                repository_id: "fixture".to_string(),
                revision: "abc123".to_string(),
            }),
        })
        .unwrap();
    store
        .commit(intent("decision-with-evidence-event", '2'), |envelope| {
            envelope.insert_decision(decision(1))?;
            envelope.append_decision_event(
                "decision-1",
                DecisionEventSpec {
                    event_kind: "status".to_string(),
                    payload: DecisionEventPayload {
                        summary: "accepted".to_string(),
                    },
                    evidence_id: Some(evidence_id),
                    recorded_at: 10,
                },
            )?;
            Ok(String::new())
        })
        .unwrap();

    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    let stored_evidence_id: String = connection
        .query_row(
            "SELECT evidence_id FROM decision_events
             WHERE decision_id='decision-1' AND event_ordinal=1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(stored_evidence_id, handle.evidence_id);
    let tip = store.tip().unwrap();
    let retirement = store.commit(intent("retire-event-evidence", '3'), |envelope| {
        envelope.retire_evidence("evidence-object")?;
        Ok(String::new())
    });
    assert_eq!(retirement.unwrap_err(), KernelError::Conflict);
    assert_eq!(store.tip().unwrap(), tip);
    assert_eq!(store.read_artifact(&handle).unwrap(), b"fixture evidence");
    store
        .commit(intent("retire-event-owner", '4'), |envelope| {
            envelope.retire_decision("decision-object-1")?;
            envelope.retire_evidence("evidence-object")?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        store.read_artifact(&handle).unwrap_err().kind(),
        kernel::ArtifactErrorKind::ReferenceUnavailable
    );
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM durable_text_redactions
             WHERE owner_kind='decision_events' AND owner_id='decision-1:1'
               AND field_name='evidence_id'"
        ),
        0
    );
}

#[test]
fn decisions_for_objects_as_of_returns_only_requested_live_rows() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let inserted = store
        .commit(intent("decisions", '1'), |envelope| {
            envelope.insert_decision(decision(1))?;
            envelope.insert_decision(decision(2))?;
            envelope.insert_decision(decision(3))?;
            Ok(String::new())
        })
        .unwrap();
    let retired = store
        .commit(intent("retire", '2'), |envelope| {
            Ok(envelope.retire_decision("decision-object-2")?.result_json())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    assert_eq!(tip, retired.commit_seq);

    let ids = |rows: Vec<kernel::DecisionRow>| -> Vec<String> {
        let mut ids: Vec<String> = rows.into_iter().map(|row| row.object_id).collect();
        ids.sort();
        ids
    };
    let requested = [
        "decision-object-1".to_string(),
        "decision-object-2".to_string(),
        "decision-object-9".to_string(),
    ];

    assert_eq!(
        ids(store.decisions_for_objects_as_of(&requested, tip).unwrap()),
        ["decision-object-1"]
    );
    assert_eq!(
        ids(store
            .decisions_for_objects_as_of(&requested, inserted.commit_seq)
            .unwrap()),
        ["decision-object-1", "decision-object-2"]
    );
    let full = store.slice_as_of(tip).unwrap();
    assert_eq!(
        store
            .decisions_for_objects_as_of(&["decision-object-3".to_string()], tip)
            .unwrap(),
        full.decisions
            .into_iter()
            .filter(|row| row.object_id == "decision-object-3")
            .collect::<Vec<_>>()
    );

    // Payload sizes follow the same selection and report stored payload byte
    // lengths.
    let sizes = store.decision_payload_sizes_as_of(&requested, tip).unwrap();
    assert_eq!(sizes.len(), 1);
    let (object_id, size) = &sizes[0];
    assert_eq!(object_id, "decision-object-1");
    let live = store
        .decisions_for_objects_as_of(&requested, tip)
        .unwrap()
        .remove(0);
    let stored = serde_json::to_vec(&live.payload).unwrap();
    assert_eq!(*size, stored.len() as u64);

    assert!(
        store
            .decisions_for_objects_as_of(&[], tip)
            .unwrap()
            .is_empty()
    );
    assert!(
        store
            .decision_payload_sizes_as_of(&[], tip)
            .unwrap()
            .is_empty()
    );
    // An empty batch still validates its snapshot token.
    assert_eq!(
        store.decisions_for_objects_as_of(&[], tip + 1).unwrap_err(),
        KernelError::FutureSnapshot
    );
    assert_eq!(
        store.decisions_for_objects_as_of(&[], -1).unwrap_err(),
        KernelError::InvalidInput
    );
    assert_eq!(
        store
            .decision_payload_sizes_as_of(&[], tip + 1)
            .unwrap_err(),
        KernelError::FutureSnapshot
    );
    assert_eq!(
        store
            .decisions_for_objects_as_of(&requested, tip + 1)
            .unwrap_err(),
        KernelError::FutureSnapshot
    );
    assert_eq!(
        store
            .decision_payload_sizes_as_of(&requested, tip + 1)
            .unwrap_err(),
        KernelError::FutureSnapshot
    );
    assert_eq!(
        store
            .decisions_for_objects_as_of(&requested, -1)
            .unwrap_err(),
        KernelError::InvalidInput
    );

    let many: Vec<String> = (0..1_200)
        .map(|index| format!("decision-object-{index}"))
        .collect();
    assert_eq!(
        ids(store.decisions_for_objects_as_of(&many, tip).unwrap()),
        ["decision-object-1", "decision-object-3"]
    );
}

#[test]
fn corrections_preserve_old_rows_and_reauthor_observation_dependencies() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("seed-slice", 'b'), |envelope| {
            envelope.insert_decision(decision(1))?;
            let mut independent = decision(2);
            independent.source_id = "independent-decision".to_string();
            envelope.insert_decision(independent)?;
            envelope.insert_observation(observation(1, "decision-object-1"))?;
            Ok(String::new())
        })
        .unwrap();

    let before = store.known_as_of(2).unwrap();
    assert!(
        before
            .objects
            .iter()
            .any(|row| row.object_id == "decision-object-1")
    );
    assert!(
        !before
            .objects
            .iter()
            .any(|row| row.object_id == "decision-object-3")
    );
    store
        .commit(intent("correct", 'c'), |envelope| {
            let mut replacement = decision(3);
            replacement.source_revision = 2;
            envelope.correct_decision("decision-object-1", replacement)?;
            let mut replacement = observation(2, "decision-object-2");
            replacement.source_revision = 2;
            envelope.correct_observation("observation-object-1", replacement)?;
            Ok(String::new())
        })
        .unwrap();

    let after = store.known_as_of(3).unwrap();
    assert!(
        !after
            .objects
            .iter()
            .any(|row| row.object_id == "decision-object-1")
    );
    assert!(
        after
            .objects
            .iter()
            .any(|row| row.object_id == "decision-object-3")
    );

    assert_eq!(
        inspect_i64(directory.path(), "SELECT COUNT(*) FROM decisions"),
        3
    );
    assert_eq!(
        inspect_i64(directory.path(), "SELECT COUNT(*) FROM observations"),
        2
    );
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM observation_dependencies"
        ),
        2
    );
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    let corrected_dependency: String = connection
        .query_row(
            "SELECT dependency_object_id FROM observation_dependencies
             WHERE observation_id='observation-2'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(corrected_dependency, "decision-object-2");
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM decisions
             WHERE decision_id='decision-1' AND invalidated_commit_seq=3
             AND superseded_by='decision-object-3'"
        ),
        1
    );

    let error = store
        .commit(intent("correct-dead", 'd'), |envelope| {
            envelope.correct_decision("decision-object-1", decision(4))?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::NotFound);

    let unbumped = store
        .commit(intent("unbumped", 'e'), |envelope| {
            let mut replacement = decision(4);
            replacement.source_revision = 2;
            envelope.correct_decision("decision-object-3", replacement)?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(unbumped, KernelError::Conflict);

    store
        .commit(intent("retire-observation", 'f'), |envelope| {
            Ok(envelope
                .retire_observation("observation-object-2")?
                .result_json())
        })
        .unwrap();
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM observations
             WHERE observation_id='observation-2' AND invalidated_commit_seq=4
             AND superseded_by IS NULL"
        ),
        1
    );
}

#[test]
fn live_dependent_observations_follow_the_dependency_edge_and_drop_retired_rows() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("seed", 'a'), |envelope| {
            envelope.insert_decision(decision(1))?;
            envelope.insert_decision(decision(2))?;
            envelope.insert_observation(observation(1, "decision-object-1"))?;
            envelope.insert_observation(observation(2, "decision-object-1"))?;
            envelope.insert_observation(observation(3, "decision-object-2"))?;
            let mut other_kind = observation(4, "decision-object-1");
            other_kind.observation_kind = "classification".to_string();
            envelope.insert_observation(other_kind)?;
            let mut other_edge = observation(5, "decision-object-1");
            other_edge.dependencies[0].dependency_kind = "classifies".to_string();
            envelope.insert_observation(other_edge)?;
            // Same edge and kind, another writer: excluded by source kind.
            let mut other_writer = observation(6, "decision-object-1");
            other_writer.source_kind = "other-producer".to_string();
            envelope.insert_observation(other_writer)?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("read-and-retire", 'b'), |envelope| {
            assert_eq!(
                envelope.live_dependent_observations(&fixture_dependents(
                    "decision-object-1",
                    "implements",
                    "implementation"
                ))?,
                ["observation-object-1", "observation-object-2"]
            );
            assert_eq!(
                envelope.live_dependent_observations(&DependentObservationQuery {
                    source_kind: "other-producer",
                    ..fixture_dependents("decision-object-1", "implements", "implementation")
                })?,
                ["observation-object-6"]
            );
            assert!(
                envelope
                    .live_dependent_observations(&DependentObservationQuery {
                        scope_id: Some("scope:elsewhere"),
                        ..fixture_dependents("decision-object-1", "implements", "implementation")
                    })?
                    .is_empty(),
                "an unscoped row does not match a scoped query"
            );
            assert_eq!(
                envelope.live_dependent_observations(&fixture_dependents(
                    "decision-object-1",
                    "classifies",
                    "implementation"
                ))?,
                ["observation-object-5"]
            );
            assert_eq!(
                envelope.live_dependent_observations(&fixture_dependents(
                    "decision-object-1",
                    "implements",
                    "classification"
                ))?,
                ["observation-object-4"]
            );
            assert!(
                envelope
                    .live_dependent_observations(&fixture_dependents(
                        "decision-object-9",
                        "implements",
                        "implementation"
                    ))?
                    .is_empty()
            );
            // A retirement in this envelope is visible to the next call.
            envelope.retire_observation("observation-object-1")?;
            assert_eq!(
                envelope.live_dependent_observations(&fixture_dependents(
                    "decision-object-1",
                    "implements",
                    "implementation"
                ))?,
                ["observation-object-2"]
            );
            Ok(String::new())
        })
        .unwrap();
}

#[test]
fn live_dependent_observations_are_ordered_by_commit_then_object_id() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    // The later commit inserts its rows in reverse-lexical order; the earlier
    // commit's row sorts first whatever its id.
    store
        .commit(intent("first", 'a'), |envelope| {
            envelope.insert_decision(decision(1))?;
            envelope.insert_observation(observation(9, "decision-object-1"))?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("second", 'b'), |envelope| {
            envelope.insert_observation(observation(3, "decision-object-1"))?;
            envelope.insert_observation(observation(2, "decision-object-1"))?;
            envelope.insert_observation(observation(1, "decision-object-1"))?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("read", 'c'), |envelope| {
            assert_eq!(
                envelope.live_dependent_observations(&fixture_dependents(
                    "decision-object-1",
                    "implements",
                    "implementation"
                ))?,
                [
                    "observation-object-9",
                    "observation-object-1",
                    "observation-object-2",
                    "observation-object-3",
                ]
            );
            Ok(String::new())
        })
        .unwrap();
}

#[test]
fn a_secret_bearing_slice_identifier_is_refused_rather_than_redacted() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);

    // Every identifier is a lookup key somewhere, so none of them may carry a
    // detected secret: redaction would alias distinct values onto one row.
    let mut secret_object = decision(1);
    secret_object.object_id = format!("decision-{SECRET}");
    let mut secret_decision = decision(2);
    secret_decision.decision_id = format!("decision-{SECRET}");
    let mut secret_source = decision(3);
    secret_source.source_id = format!("src/{SECRET}");
    let mut secret_observation = observation(1, "decision-object-9");
    secret_observation.observation_id = format!("observation-{SECRET}");
    let mut secret_dependency = observation(2, &format!("decision-{SECRET}"));
    secret_dependency.observation_id = "observation-2".to_string();
    for (label, result) in [
        (
            "object_id",
            store.commit(intent("secret-object", '1'), |envelope| {
                envelope.insert_decision(secret_object)?;
                Ok(String::new())
            }),
        ),
        (
            "decision_id",
            store.commit(intent("secret-decision", '2'), |envelope| {
                envelope.insert_decision(secret_decision)?;
                Ok(String::new())
            }),
        ),
        (
            "source_id",
            store.commit(intent("secret-source", '3'), |envelope| {
                envelope.insert_decision(secret_source)?;
                Ok(String::new())
            }),
        ),
        (
            "observation_id",
            store.commit(intent("secret-observation", '4'), |envelope| {
                envelope.insert_observation(secret_observation)?;
                Ok(String::new())
            }),
        ),
        (
            "dependency_object_id",
            store.commit(intent("secret-dependency", '5'), |envelope| {
                envelope.insert_observation(secret_dependency)?;
                Ok(String::new())
            }),
        ),
    ] {
        assert_eq!(result.unwrap_err(), KernelError::InvalidInput, "{label}");
    }
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_kind IN ('decision','observation')"
        ),
        0
    );
    assert!(
        !family_bytes(directory.path())
            .windows(SECRET.len())
            .any(|window| window == SECRET.as_bytes())
    );
}

/// A decision's commit admits an object id of 512 bytes and a lineage of 8,192 bytes, and refuses one byte more
/// of either with the invalid-input error, writing nothing; a correction's replacement meets the id's bound too.
/// The bounds count bytes, so an id of 512 bytes in two-byte characters is admitted.
#[test]
fn a_decision_commit_bounds_its_object_id_and_its_lineage() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let decisions = || {
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_kind='decision'",
        )
    };
    let sized = |object_id: String, source_id: String| DecisionSpec {
        object_id,
        source_id,
        ..decision(1)
    };
    let id_at_bound = "é".repeat(256);
    // Two-byte characters, so a bound counted in characters admits the lineage one byte past it.
    let lineage_at_bound = "é".repeat(4096);
    let mut written = 0;
    for (index, (object_id, source_id)) in [
        (id_at_bound.clone(), "decision".to_string()),
        ("at-bound-lineage".to_string(), lineage_at_bound.clone()),
    ]
    .into_iter()
    .enumerate()
    {
        store
            .commit(intent(&format!("at-bound-{index}"), '1'), |envelope| {
                envelope.insert_decision(DecisionSpec {
                    decision_id: format!("at-bound-decision-{index}"),
                    ..sized(object_id, source_id)
                })?;
                Ok(String::new())
            })
            .unwrap();
        written += 1;
        assert_eq!(decisions(), written);
    }
    let tip = store.tip().unwrap();
    for (label, object_id, source_id) in [
        (
            "object id",
            format!("{id_at_bound}x"),
            "decision".to_string(),
        ),
        (
            "lineage",
            "past-bound".to_string(),
            format!("{lineage_at_bound}x"),
        ),
    ] {
        let inserted = store.commit(intent(&format!("past-{label}"), '2'), |envelope| {
            envelope.insert_decision(DecisionSpec {
                decision_id: "past-bound-decision".to_string(),
                ..sized(object_id, source_id)
            })?;
            Ok(String::new())
        });
        assert_eq!(inserted.unwrap_err(), KernelError::InvalidInput, "{label}");
    }
    // A correction keeps its predecessor's lineage, which the predecessor's commit bounded, so its object id is the
    // bound a correction meets here.
    let corrected = store.commit(intent("correct-object-id", '3'), |envelope| {
        envelope.correct_decision(
            "at-bound-lineage",
            DecisionSpec {
                decision_id: "past-bound-replacement".to_string(),
                source_revision: 2,
                ..sized(format!("{id_at_bound}x"), lineage_at_bound.clone())
            },
        )?;
        Ok(String::new())
    });
    assert_eq!(corrected.unwrap_err(), KernelError::InvalidInput);
    assert_eq!((store.tip().unwrap(), decisions()), (tip, written));
    // The same correction within both bounds is admitted.
    store
        .commit(intent("correct-within", '4'), |envelope| {
            envelope.correct_decision(
                "at-bound-lineage",
                DecisionSpec {
                    decision_id: "within-bound-replacement".to_string(),
                    source_revision: 2,
                    ..sized("within-bound".to_string(), lineage_at_bound.clone())
                },
            )?;
            Ok(String::new())
        })
        .unwrap();
}

/// A fact an earlier build stored past a bound, with a lineage of 8,193 bytes or an object id of 513, keeps it: a
/// replacement that names the stored long lineage is refused, as a successor and as a fold, and so is a fold whose
/// replacement names the stored long id; the fact of the long lineage still folds into a live fact of that lineage
/// when the request names a lineage within the bound; and both retire. A bound checked on the insert alone lets the
/// three refused corrections through, one checked only where no survivor stands lets the refused folds through, and
/// one that also judges a stored lineage refuses the fold that commits.
#[test]
fn a_fact_an_earlier_build_stored_past_a_bound_takes_no_successor_and_retires() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let long_lineage = "l".repeat(8193);
    let long_id = "i".repeat(513);
    let spec = |decision_id: &str, object_id: &str, source_id: &str, revision: i64| DecisionSpec {
        decision_id: decision_id.to_string(),
        object_id: object_id.to_string(),
        source_id: source_id.to_string(),
        source_revision: revision,
        ..decision(1)
    };
    kernel::earlier_build_ids::admit(|| {
        store.commit(intent("earlier-build", '1'), |envelope| {
            envelope.insert_decision(spec("d-lineage", "long-lineage", &long_lineage, 1))?;
            envelope.insert_decision(spec("d-lineage-2", "long-lineage-2", &long_lineage, 2))?;
            envelope.insert_decision(spec("d-short", "short", "shared", 1))?;
            envelope.insert_decision(spec("d-long-id", &long_id, "shared", 2))?;
            Ok(String::new())
        })
    })
    .unwrap();
    let tip = store.tip().unwrap();
    for (label, replaced, replacement) in [
        (
            "a successor on the long lineage",
            "long-lineage",
            spec("d-successor", "successor", &long_lineage, 3),
        ),
        (
            "a fold into the long id",
            "short",
            spec("d-fold", &long_id, "shared", 3),
        ),
        (
            "a fold that names the long lineage",
            "long-lineage",
            spec("d-fold-3", "long-lineage-2", &long_lineage, 3),
        ),
    ] {
        let corrected = store.commit(intent(label, '2'), |envelope| {
            envelope.correct_decision(replaced, replacement)?;
            Ok(String::new())
        });
        assert_eq!(corrected.unwrap_err(), KernelError::InvalidInput, "{label}");
    }
    assert_eq!(store.tip().unwrap(), tip);
    store
        .commit(intent("fold-on-the-long-lineage", '3'), |envelope| {
            envelope.correct_decision(
                "long-lineage",
                spec("d-fold-2", "long-lineage-2", "within-the-bound", 3),
            )?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("retire", '4'), |envelope| {
            envelope.retire_decision("long-lineage-2")?;
            envelope.retire_decision(&long_id)?;
            Ok(String::new())
        })
        .unwrap();
    // The fold linked the long lineage's fact to its survivor; both survivors retired; the short fact stands.
    let effects = format!(
        "SELECT COUNT(*) FROM object_registry WHERE (object_id='long-lineage' AND superseded_by='long-lineage-2')
         OR (object_id IN ('long-lineage-2','{long_id}') AND superseded_by IS NULL AND invalidated_commit_seq > 0)
         OR (object_id='short' AND invalidated_commit_seq IS NULL)"
    );
    assert_eq!(inspect_i64(directory.path(), &effects), 4);
}

#[test]
fn a_secret_bearing_selector_cannot_reach_another_decision() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    // A live decision whose ids equal the placeholder form a redacted selector
    // would collapse to.
    let mut placeholder = decision(1);
    placeholder.decision_id = "decision-<ANTHROPIC_API_KEY_REDACTED>".to_string();
    placeholder.object_id = "object-<ANTHROPIC_API_KEY_REDACTED>".to_string();
    store
        .commit(intent("placeholder", '1'), |envelope| {
            envelope.insert_decision(placeholder)?;
            Ok(String::new())
        })
        .unwrap();

    let event = DecisionEventSpec {
        event_kind: "note".to_string(),
        payload: DecisionEventPayload {
            summary: "appended through a redacted selector".to_string(),
        },
        evidence_id: None,
        recorded_at: 1,
    };
    let error = store
        .commit(intent("append", '2'), |envelope| {
            envelope.append_decision_event(&format!("decision-{SECRET}"), event)?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::InvalidInput);
    for (label, result) in [
        (
            "correct",
            store.commit(intent("correct", '3'), |envelope| {
                let mut replacement = decision(2);
                replacement.source_revision = 2;
                envelope.correct_decision(&format!("object-{SECRET}"), replacement)?;
                Ok(String::new())
            }),
        ),
        (
            "retire",
            store.commit(intent("retire", '4'), |envelope| {
                envelope.retire_decision(&format!("object-{SECRET}"))?;
                Ok(String::new())
            }),
        ),
    ] {
        assert_eq!(result.unwrap_err(), KernelError::InvalidInput, "{label}");
    }
    assert_eq!(
        inspect_i64(directory.path(), "SELECT COUNT(*) FROM decision_events"),
        0,
        "a redacted selector reached the placeholder-named decision"
    );
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM decisions WHERE invalidated_commit_seq IS NOT NULL"
        ),
        0
    );
}

/// A decision's attribution is stored as two named members behind its text and read by those names alone. A payload that
/// stores the two texts as a list names nobody, and one that lacks a text, or lists a third, is refused.
#[test]
fn an_attribution_is_stored_and_read_by_its_named_members() {
    let dir = tempfile::tempdir().unwrap();
    let store = KernelStore::open(dir.path()).unwrap();
    seed_domain(&store);
    let named = DecisionAttribution {
        author: Some("alice".to_string()),
        applies_to: Some("bob".to_string()),
    };
    let write = |key: &str, attribution: DecisionAttribution| {
        store.commit(intent(key, 'd'), |envelope| {
            envelope.insert_attributed_decision(decision(1), attribution)?;
            Ok(String::new())
        })
    };
    write("named", named.clone()).unwrap();
    let db = Connection::open(dir.path().join("kernel.sqlite")).unwrap();
    let stored: String = db
        .query_row(
            "SELECT CAST(decision_payload AS TEXT) FROM decisions",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let text =
        r#"{"summary":"decision 1","rationale":"because 1","author":"alice","applies_to":"bob"}"#;
    assert_eq!(stored, text);
    let ids = ["decision-object-1".to_string()];
    let tip = store.tip().unwrap();
    let read = || {
        let rows = store.decisions_for_objects_as_of(&ids, tip);
        rows.map(|mut rows| rows.remove(0))
            .map(|row| (row.attribution, row.payload.summary))
    };
    assert_eq!(read().unwrap(), (named, "decision 1".to_string()));
    let rewrite = |payload: &str| {
        db.execute(
            "UPDATE decisions SET decision_payload=CAST(?1 AS BLOB)",
            [payload],
        )
        .unwrap();
    };
    rewrite(r#"["decision 1","because 1"]"#);
    assert_eq!(
        read().unwrap(),
        (DecisionAttribution::default(), "decision 1".to_string())
    );
    for refused in [
        r#"["decision 1","because 1","alice"]"#,
        r#"{"author":"alice"}"#,
        r#"{"summary":"s","rationale":"r","author":7}"#,
        r#"{"summary":"s","rationale":"r","applies_to":["alice"]}"#,
        r#"{"summary":"s","rationale":"r","author":"a","author":"a"}"#,
        // A `null` name is refused: read as absent, `applies_to` would say that the store names no principal the decision applies to.
        r#"{"summary":"s","rationale":"r","author":null,"applies_to":"bob"}"#,
        r#"{"summary":"s","rationale":"r","author":"bob","applies_to":null}"#,
    ] {
        rewrite(refused);
        let row = read();
        assert!(
            matches!(row, Err(KernelError::CorruptCanonicalRow)),
            "{refused}: {row:?}"
        );
    }
}

/// A name that holds a secret is refused at each write that takes it, an insert and a correction, and neither is masked
/// nor stored.
#[test]
fn an_attribution_with_a_secret_is_refused_at_an_insert_and_a_correction() {
    let dir = tempfile::tempdir().unwrap();
    let store = KernelStore::open(dir.path()).unwrap();
    seed_domain(&store);
    let insert = |key: &str, spec, attribution: DecisionAttribution| {
        store.commit(intent(key, 'd'), |envelope| {
            envelope.insert_attributed_decision(spec, attribution)?;
            Ok(String::new())
        })
    };
    insert("first", decision(1), DecisionAttribution::default()).unwrap();
    let correct = |key: &str, attribution: DecisionAttribution| {
        store.commit(intent(key, 'e'), |envelope| {
            let replaced = "decision-object-1";
            envelope.supersede_attributed_decision(replaced, decision(2), attribution)?;
            Ok(String::new())
        })
    };
    let tip = store.tip().unwrap();
    let secret = || Some(SECRET.to_string());
    for (name, author, applies_to) in [("author", secret(), None), ("applies_to", None, secret())] {
        let attribution = DecisionAttribution { author, applies_to };
        let inserted = insert(name, decision(2), attribution.clone());
        assert!(
            matches!(inserted, Err(KernelError::InvalidInput)),
            "{name}: {inserted:?}"
        );
        let corrected = correct(name, attribution);
        assert!(
            matches!(corrected, Err(KernelError::InvalidInput)),
            "{name}: {corrected:?}"
        );
        assert_eq!(
            store.tip().unwrap(),
            tip,
            "{name}: a refused write moved the tip"
        );
    }
    // The names alone were at fault.
    let clean = DecisionAttribution {
        author: Some("alice".to_string()),
        applies_to: Some("alice".to_string()),
    };
    correct("clean", clean).unwrap();
}

#[test]
fn corrections_reject_cross_domain_replacements() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("second-domain", '1'), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain-2".to_string(),
                object_id: "domain-object-2".to_string(),
                name: "fixture-2".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "domain-2".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("cross-domain-seed", '2'), |envelope| {
            envelope.insert_decision(decision(1))?;
            envelope.insert_observation(observation(1, "decision-object-1"))?;
            Ok(String::new())
        })
        .unwrap();

    let moved_decision = store
        .commit(intent("cross-domain-decision", '3'), |envelope| {
            let mut replacement = decision(2);
            replacement.domain_id = "domain-2".to_string();
            replacement.source_revision = 2;
            envelope.correct_decision("decision-object-1", replacement)?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(moved_decision, KernelError::InvalidInput);

    let moved_observation = store
        .commit(intent("cross-domain-observation", '4'), |envelope| {
            let mut replacement = observation(2, "decision-object-1");
            replacement.domain_id = "domain-2".to_string();
            replacement.source_revision = 2;
            envelope.correct_observation("observation-object-1", replacement)?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(moved_observation, KernelError::InvalidInput);

    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE invalidated_commit_seq IS NOT NULL"
        ),
        0
    );
}

/// An observation's successor stands under its predecessor's scope object, as a decision's does: another scope and none
/// are refused, and the same one is taken.
#[test]
fn an_observations_successor_stands_under_its_predecessors_scope() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let under = |index: i64, scope_id: Option<&str>| ObservationSpec {
        scope_id: scope_id.map(str::to_string),
        source_id: "observation".to_string(),
        ..observation(index, "decision-object-1")
    };
    let seeded = store.commit(intent("seed", '2'), |envelope| {
        envelope.insert_scope(branch_scope("left"))?;
        envelope.insert_scope(branch_scope("right"))?;
        envelope.insert_decision(decision(1))?;
        envelope.insert_observation(under(1, Some("left")))?;
        Ok(String::new())
    });
    seeded.unwrap();
    for (key, scope_id, refused) in [
        ("other", Some("right"), true),
        ("none", None, true),
        ("same", Some("left"), false),
    ] {
        let corrected = store.commit(intent(key, '3'), |envelope| {
            envelope.correct_observation("observation-object-1", under(2, scope_id))?;
            Ok(String::new())
        });
        let expected = refused.then_some(KernelError::InvalidInput);
        assert_eq!(corrected.err(), expected, "{key}");
    }
}

fn subject_request(object_id: &str, kind: EventKind) -> AdmissionRequest {
    AdmissionRequest {
        candidate_id: None,
        subject_object_id: Some(object_id.to_string()),
        source_class: Some(SourceClass::TrustedLocalCode),
        taint_class: Some(TaintClass::CurrentCode),
        event: AdmissionEvent {
            kind,
            trigger_object_id: None,
            approval_object_id: None,
            evidence_id: None,
            reason: format!("{kind:?}"),
        },
    }
}

fn live_decision_objects(store: &KernelStore) -> Vec<(String, Option<String>)> {
    let tip = store.tip().unwrap();
    store
        .object_history_as_of(tip)
        .unwrap()
        .objects
        .into_iter()
        .filter(|object| object.object_kind == "decision")
        .map(|object| {
            (
                object.object_id,
                object
                    .invalidated_commit_seq
                    .map(|_| object.superseded_by.unwrap_or_default()),
            )
        })
        .collect()
}

#[test]
fn supersede_decision_replaces_a_live_predecessor_and_folds_merges_into_a_survivor() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("seed", '1'), |envelope| {
            envelope.insert_decision(decision(1))?;
            envelope.insert_decision(decision(2))?;
            Ok(String::new())
        })
        .unwrap();

    // Revision: the replacement is a new row, the predecessor names it.
    let revised = store
        .commit(intent("revise", '2'), |envelope| {
            let outcome = envelope.supersede_decision("decision-object-1", decision(3))?;
            assert_eq!(outcome.object_id, "decision-object-3");
            Ok(String::new())
        })
        .unwrap();
    let live = store.known_as_of(revised.commit_seq).unwrap();
    let live_ids: Vec<_> = live
        .objects
        .iter()
        .filter(|object| object.object_kind == "decision")
        .map(|object| object.object_id.as_str())
        .collect();
    assert_eq!(live_ids, ["decision-object-2", "decision-object-3"]);
    assert!(live_decision_objects(&store).contains(&(
        "decision-object-1".to_string(),
        Some("decision-object-3".to_string())
    )));

    // Merge: two predecessors name one already-live survivor in one envelope;
    // no row is written for the survivor.
    store
        .commit(intent("survivor", '3'), |envelope| {
            envelope.insert_decision(decision(4))?;
            Ok(String::new())
        })
        .unwrap();
    let merged = store
        .commit(intent("merge", '4'), |envelope| {
            let first = envelope.supersede_decision("decision-object-2", decision(4))?;
            let second = envelope.supersede_decision("decision-object-3", decision(4))?;
            assert_eq!(first.decision_id, "decision-4");
            assert_eq!(second.object_id, "decision-object-4");
            Ok(String::new())
        })
        .unwrap();
    let live = store.known_as_of(merged.commit_seq).unwrap();
    let live_ids: Vec<_> = live
        .objects
        .iter()
        .filter(|object| object.object_kind == "decision")
        .map(|object| object.object_id.as_str())
        .collect();
    assert_eq!(live_ids, ["decision-object-4"]);
    let history = live_decision_objects(&store);
    for predecessor in ["decision-object-2", "decision-object-3"] {
        assert!(history.contains(&(
            predecessor.to_string(),
            Some("decision-object-4".to_string())
        )));
    }
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM decisions WHERE object_id='decision-object-4'"
        ),
        1
    );
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM change_event WHERE commit_seq=(SELECT MAX(commit_seq) FROM commit_log)"
        ),
        2
    );

    // A survivor cannot supersede itself.
    let self_reference = store
        .commit(intent("self", '5'), |envelope| {
            envelope.supersede_decision("decision-object-4", decision(4))?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(self_reference, KernelError::InvalidInput);
}

#[test]
fn supersede_decision_refuses_a_quarantined_predecessor() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("seed", '1'), |envelope| {
            envelope.insert_decision(decision(1))?;
            envelope
                .record_admission(subject_request("decision-object-1", EventKind::Quarantine))?;
            Ok(String::new())
        })
        .unwrap();

    let refused = store
        .commit(intent("supersede", '2'), |envelope| {
            envelope.supersede_decision("decision-object-1", decision(2))?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(refused, KernelError::AdmissionPolicy);
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE invalidated_commit_seq IS NOT NULL"
        ),
        0
    );
    let missing = store
        .commit(intent("missing", '3'), |envelope| {
            envelope.supersede_decision("decision-object-9", decision(2))?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(missing, KernelError::NotFound);
}

/// A supersession whose replacement is already live folds the predecessor
/// into that survivor, so the survivor's lineage is judged as well.
#[test]
fn a_fold_refuses_a_quarantined_survivor() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("seed", '1'), |envelope| {
            envelope.insert_decision(decision(1))?;
            envelope.insert_decision(decision(2))?;
            envelope.insert_decision(decision(3))?;
            envelope
                .record_admission(subject_request("decision-object-3", EventKind::Quarantine))?;
            Ok(String::new())
        })
        .unwrap();

    // The survivor's revision advances past the predecessor's, so only the
    // lineage guard stands between this fold and the write.
    let barred_survivor = store
        .commit(intent("fold-into-quarantined", '2'), |envelope| {
            envelope.supersede_decision("decision-object-2", decision(3))?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(barred_survivor, KernelError::AdmissionPolicy);
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE invalidated_commit_seq IS NOT NULL OR superseded_by IS NOT NULL"
        ),
        0
    );

    store
        .commit(intent("fold", '3'), |envelope| {
            envelope.supersede_decision("decision-object-1", decision(2))?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_id = 'decision-object-1' AND superseded_by = 'decision-object-2'"
        ),
        1
    );
}

#[test]
fn a_poisoned_envelope_refuses_every_later_slice_mutation() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("first", '1'), |envelope| {
            envelope.insert_decision(decision(1))?;
            Ok(String::new())
        })
        .unwrap();

    // The failed insert writes `decision-object-2` to `object_registry` before
    // detecting duplicate `decision-1`; the callback swallows that failure.
    let mut duplicate = decision(2);
    duplicate.decision_id = "decision-1".to_string();
    let error = store
        .commit(intent("poison", '2'), |envelope| {
            assert_eq!(
                envelope.insert_decision(duplicate).unwrap_err(),
                KernelError::Conflict
            );
            // Valid on their own, but the envelope already recorded a failure.
            assert_eq!(
                envelope.insert_decision(decision(3)).unwrap_err(),
                KernelError::Conflict
            );
            assert_eq!(
                envelope
                    .insert_observation(observation(1, "decision-object-1"))
                    .unwrap_err(),
                KernelError::Conflict
            );
            assert_eq!(
                envelope.retire_decision("decision-object-1").unwrap_err(),
                KernelError::Conflict
            );
            Ok("swallowed".to_string())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::Conflict);
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_kind IN ('decision','observation')"
        ),
        1
    );
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_id='decision-object-2'"
        ),
        0,
        "a swallowed failure committed a registry row"
    );
    assert_eq!(
        inspect_i64(directory.path(), "SELECT COUNT(*) FROM commit_log"),
        2
    );
}

#[test]
fn a_correction_cannot_relabel_a_predecessor_below_its_class() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("seed-secret", 'b'), |envelope| {
            let mut secret = decision(1);
            secret.sensitivity = Sensitivity::Secret;
            envelope.insert_decision(secret)?;
            let mut secret = observation(1, "decision-object-1");
            secret.sensitivity = Sensitivity::Secret;
            envelope.insert_observation(secret)?;
            // A live normal decision that a later correction will try to fold
            // the secret predecessor into.
            let mut survivor = decision(5);
            survivor.source_revision = 5;
            envelope.insert_decision(survivor)?;
            Ok(String::new())
        })
        .unwrap();

    // A replacement asserting normal is written at the predecessor's secret.
    store
        .commit(intent("correct-down", 'c'), |envelope| {
            let mut replacement = decision(2);
            replacement.source_revision = 2;
            replacement.sensitivity = Sensitivity::Normal;
            envelope.correct_decision("decision-object-1", replacement)?;
            let mut replacement = observation(2, "decision-object-2");
            replacement.source_revision = 2;
            replacement.sensitivity = Sensitivity::Normal;
            envelope.correct_observation("observation-object-1", replacement)?;
            Ok(String::new())
        })
        .unwrap();
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    let classes: Vec<(String, String)> = connection
        .prepare(
            "SELECT object_id,sensitivity_class FROM object_registry
             WHERE object_id IN ('decision-object-2','observation-object-2')
             ORDER BY object_id",
        )
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    assert_eq!(
        classes,
        vec![
            ("decision-object-2".to_string(), "secret".to_string()),
            ("observation-object-2".to_string(), "secret".to_string()),
        ]
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT sensitivity_class FROM decisions WHERE object_id='decision-object-2'",
                [],
                |row| row.get::<_, String>(0),
            )
            .unwrap(),
        "secret"
    );

    // Folding the (now secret) decision into the live normal survivor would
    // publish it under the survivor's weaker class, so the fold is refused and
    // the predecessor stays live.
    let error = store
        .commit(intent("fold-down", 'd'), |envelope| {
            let mut into_survivor = decision(5);
            into_survivor.source_revision = 6;
            envelope.correct_decision("decision-object-2", into_survivor)?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::InvalidInput);
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry
             WHERE object_id='decision-object-2' AND invalidated_commit_seq IS NULL"
        ),
        1
    );

    // The class the correction itself asserts binds the fold the same way: a
    // normal predecessor corrected with a secret replacement cannot land in a
    // normal survivor either.
    store
        .commit(intent("normal-predecessor", 'e'), |envelope| {
            let mut normal = decision(7);
            normal.source_revision = 7;
            envelope.insert_decision(normal)?;
            Ok(String::new())
        })
        .unwrap();
    let error = store
        .commit(intent("fold-secret-assertion", 'f'), |envelope| {
            let mut into_survivor = decision(5);
            into_survivor.source_revision = 8;
            into_survivor.sensitivity = Sensitivity::Secret;
            envelope.correct_decision("decision-object-7", into_survivor)?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::InvalidInput);
    assert_eq!(
        inspect_i64(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry
             WHERE object_id='decision-object-7' AND invalidated_commit_seq IS NULL"
        ),
        1
    );
}

#[test]
fn a_decision_citing_evidence_is_classified_no_lower_than_that_evidence() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let handle = store
        .ingest_artifact(ArtifactIngestRequest {
            intent: intent("secret-evidence", '1'),
            payload: b"secret fixture evidence".to_vec(),
            evidence_id: "secret-evidence".to_string(),
            object_id: "secret-evidence-object".to_string(),
            object_kind: "evidence".to_string(),
            domain_id: "domain".to_string(),
            source_kind: "fixture".to_string(),
            source_id: "evidence".to_string(),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: Sensitivity::Secret,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: Some(RepositoryProvenance {
                repository_id: "fixture".to_string(),
                revision: "abc123".to_string(),
            }),
        })
        .unwrap();
    assert_eq!(handle.evidence_id, "secret-evidence");

    // Both a decision and an observation asserting normal over that evidence
    // are stored at the evidence's class.
    store
        .commit(intent("cite-secret", '2'), |envelope| {
            let mut cites = decision(1);
            cites.evidence_id = Some("secret-evidence".to_string());
            cites.sensitivity = Sensitivity::Normal;
            envelope.insert_decision(cites)?;
            let mut observes = observation(1, "decision-object-1");
            observes.evidence_id = Some("secret-evidence".to_string());
            observes.sensitivity = Sensitivity::Normal;
            envelope.insert_observation(observes)?;
            Ok(String::new())
        })
        .unwrap();
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    let classes: Vec<(String, String)> = connection
        .prepare(
            "SELECT object_id,sensitivity_class FROM object_registry
             WHERE object_id IN ('decision-object-1','observation-object-1') ORDER BY object_id",
        )
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    assert_eq!(
        classes,
        vec![
            ("decision-object-1".to_string(), "secret".to_string()),
            ("observation-object-1".to_string(), "secret".to_string()),
        ]
    );
    let rows: (String, String) = connection
        .query_row(
            "SELECT (SELECT sensitivity_class FROM decisions WHERE decision_id='decision-1'),
                    (SELECT sensitivity_class FROM observations WHERE observation_id='observation-1')",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(rows, ("secret".to_string(), "secret".to_string()));
}

#[test]
fn a_decision_serves_no_lower_than_its_cited_evidence_reads_today() {
    use kernel::Surface;

    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let payload = b"normal now, secret later".to_vec();
    let ingest = |sensitivity: Sensitivity| ArtifactIngestRequest {
        intent: intent("evidence-later-secret", '1'),
        payload: payload.clone(),
        evidence_id: "later-secret".to_string(),
        object_id: "later-secret-object".to_string(),
        object_kind: "evidence".to_string(),
        domain_id: "domain".to_string(),
        source_kind: "fixture".to_string(),
        source_id: "evidence".to_string(),
        source_revision: 1,
        media_type: "text/plain".to_string(),
        retention_class: "canonical".to_string(),
        retain_until: None,
        asserted_sensitivity: sensitivity,
        provider_egress: ProviderEgress::RemoteAllowed,
        provenance: Some(RepositoryProvenance {
            repository_id: "fixture".to_string(),
            revision: "abc123".to_string(),
        }),
    };
    store.ingest_artifact(ingest(Sensitivity::Normal)).unwrap();
    store
        .commit(intent("cite-and-admit", '2'), |envelope| {
            let mut cites = decision(1);
            cites.evidence_id = Some("later-secret".to_string());
            envelope.insert_decision(cites)?;
            envelope.record_admission(AdmissionRequest {
                candidate_id: None,
                subject_object_id: Some("decision-object-1".to_string()),
                source_class: Some(SourceClass::TrustedLocalCode),
                taint_class: Some(TaintClass::CurrentCode),
                event: AdmissionEvent {
                    kind: EventKind::Other,
                    trigger_object_id: None,
                    approval_object_id: None,
                    evidence_id: None,
                    reason: "fixture".to_string(),
                },
            })?;
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    let served = store.visible_as_of(Surface::ExplicitSearch, tip).unwrap();
    assert!(
        served
            .rows
            .iter()
            .any(|row| row.object.object_id == "decision-object-1"),
        "the decision serves while its evidence is normal"
    );

    // An idempotent replay tightens the evidence to secret. The decision's own
    // rows are immutable and still say normal; serving reads the evidence.
    store.ingest_artifact(ingest(Sensitivity::Secret)).unwrap();
    let tip = store.tip().unwrap();
    let served = store.visible_as_of(Surface::ExplicitSearch, tip).unwrap();
    assert!(
        !served
            .rows
            .iter()
            .any(|row| row.object.object_id == "decision-object-1"),
        "a decision citing now-secret evidence kept serving"
    );
}

#[test]
fn decision_pages_examine_a_bounded_row_count_and_cut_before_the_byte_bound() {
    use std::num::{NonZeroU64, NonZeroUsize};

    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let inserted = store
        .commit(intent("decisions", '1'), |envelope| {
            for index in 1..=5 {
                envelope.insert_decision(decision(index))?;
            }
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("retire", '2'), |envelope| {
            envelope.retire_decision("decision-object-2")?;
            envelope.retire_decision("decision-object-3")?;
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    let budget = kernel::applicability::EvalBudget::unbounded();
    let rows = |n| NonZeroUsize::new(n).unwrap();
    let bytes = NonZeroU64::new(1 << 20).unwrap();
    let live = |page: &kernel::DecisionPage| -> Vec<String> {
        page.decisions
            .iter()
            .map(|entry| {
                assert_eq!(entry.object.object_id, entry.decision.object_id);
                entry.object.object_id.clone()
            })
            .collect()
    };

    // Three rows are examined, two of them invalidated, so the page returns one live decision and continues.
    let first = store
        .decision_page_within_budget(tip, None, rows(3), bytes, &budget)
        .unwrap();
    assert_eq!(live(&first), ["decision-object-1"]);
    assert_eq!(first.next.as_deref(), Some("decision-object-3"));
    let second = store
        .decision_page_within_budget(tip, first.next.as_deref(), rows(3), bytes, &budget)
        .unwrap();
    assert_eq!(live(&second), ["decision-object-4", "decision-object-5"]);
    assert_eq!(second.next, None);

    // Read at the insert commit, every decision is live, and each registry row reads as it stood at that commit.
    let earlier = store
        .decision_page_within_budget(inserted.commit_seq, None, rows(8), bytes, &budget)
        .unwrap();
    assert_eq!(earlier.decisions.len(), 5);
    for entry in &earlier.decisions {
        assert_eq!(
            (
                entry.object.invalidated_commit_seq,
                entry.object.superseded_by.as_deref()
            ),
            (None, None),
            "{} carries post-snapshot registry columns",
            entry.object.object_id
        );
    }

    // A byte bound smaller than two payloads cuts the page after one live decision; one larger payload is still returned alone.
    let one = NonZeroU64::new(1).unwrap();
    let cut = store
        .decision_page_within_budget(tip, None, rows(8), one, &budget)
        .unwrap();
    assert_eq!(live(&cut), ["decision-object-1"]);
    assert_eq!(cut.next.as_deref(), Some("decision-object-3"));

    // Twin bounds one byte apart separate a cut before the crossing decision from a cut after it.
    let length = |object: &str| -> u64 {
        Connection::open_with_flags(
            directory.path().join("kernel.sqlite"),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap()
        .query_row(
            "SELECT length(decision_payload) FROM decisions WHERE object_id=?1",
            [object],
            |row| row.get::<_, i64>(0),
        )
        .unwrap() as u64
    };
    let both = length("decision-object-1") + length("decision-object-4");
    let short = store
        .decision_page_within_budget(
            tip,
            None,
            rows(8),
            NonZeroU64::new(both - 1).unwrap(),
            &budget,
        )
        .unwrap();
    assert_eq!(live(&short), ["decision-object-1"]);
    assert_eq!(short.next.as_deref(), Some("decision-object-3"));
    let exact = store
        .decision_page_within_budget(tip, None, rows(8), NonZeroU64::new(both).unwrap(), &budget)
        .unwrap();
    assert_eq!(live(&exact), ["decision-object-1", "decision-object-4"]);
    assert_eq!(exact.next.as_deref(), Some("decision-object-4"));

    // A page of only invalidated rows returns nothing live and still moves the cursor.
    let empty = store
        .decision_page_within_budget(tip, Some("decision-object-1"), rows(2), bytes, &budget)
        .unwrap();
    assert!(empty.decisions.is_empty());
    assert_eq!(empty.next.as_deref(), Some("decision-object-3"));
    // Exactly `max_rows` rows left: the page ends without a cursor.
    let last = store
        .decision_page_within_budget(tip, Some("decision-object-3"), rows(2), bytes, &budget)
        .unwrap();
    assert_eq!(live(&last), ["decision-object-4", "decision-object-5"]);
    assert_eq!(last.next, None);
    let lineage = |page: &kernel::DecisionPage| -> Vec<(String, i64)> {
        page.decisions
            .iter()
            .map(|entry| (entry.object.object_id.clone(), entry.lineage_commit_seq))
            .collect()
    };
    assert_eq!(
        lineage(&last),
        [
            ("decision-object-4".to_string(), inserted.commit_seq),
            ("decision-object-5".to_string(), inserted.commit_seq),
        ]
    );

    // Every decision shares one source lineage, so correcting 4 with 5's spec folds 4 into the live 5 without rewriting 5's row.
    let folded = store
        .commit(intent("fold", '3'), |envelope| {
            envelope.correct_decision("decision-object-4", decision(5))?;
            Ok(String::new())
        })
        .unwrap();
    let after_fold = store
        .decision_page_within_budget(folded.commit_seq, None, rows(8), bytes, &budget)
        .unwrap();
    assert_eq!(
        lineage(&after_fold),
        [
            ("decision-object-1".to_string(), inserted.commit_seq),
            ("decision-object-5".to_string(), folded.commit_seq),
        ]
    );
    assert_eq!(
        after_fold.decisions[1].object.created_commit_seq,
        inserted.commit_seq
    );
    // Read before the fold, the survivor still reports its creation commit.
    let before_fold = store
        .decision_page_within_budget(tip, Some("decision-object-4"), rows(8), bytes, &budget)
        .unwrap();
    assert_eq!(
        lineage(&before_fold),
        [("decision-object-5".to_string(), inserted.commit_seq)]
    );
    // A snapshot before the fold keeps the predecessor's live registry state.
    let predecessor = store
        .decision_page_within_budget(tip, Some("decision-object-3"), rows(1), bytes, &budget)
        .unwrap();
    assert_eq!(live(&predecessor), ["decision-object-4"]);
    assert_eq!(
        (
            predecessor.decisions[0].object.invalidated_commit_seq,
            predecessor.decisions[0].object.superseded_by.as_deref()
        ),
        (None, None)
    );

    let cancelled = kernel::applicability::EvalBudget::unbounded();
    cancelled.cancel();
    assert_eq!(
        store.decision_page_within_budget(tip, None, rows(3), bytes, &cancelled),
        Err(KernelError::Deadline)
    );
}

fn ingest_evidence(store: &KernelStore, key: &str, digest: char) -> String {
    store
        .ingest_artifact(ArtifactIngestRequest {
            intent: intent(&format!("evidence-{key}"), digest),
            payload: format!("evidence {key}").into_bytes(),
            evidence_id: format!("evidence-{key}"),
            object_id: format!("evidence-object-{key}"),
            object_kind: "evidence".to_string(),
            domain_id: "domain".to_string(),
            source_kind: "fixture".to_string(),
            source_id: format!("evidence-{key}"),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: None,
        })
        .unwrap()
        .evidence_id
}

/// Appends events to `decision_id` in one commit, each citing its evidence or nothing.
fn cite_all(
    store: &KernelStore,
    decision_id: &str,
    key: &str,
    digest: char,
    cited: &[Option<&str>],
) {
    store
        .commit(intent(&format!("cite-{key}"), digest), |envelope| {
            for evidence_id in cited {
                envelope.append_decision_event(
                    decision_id,
                    DecisionEventSpec {
                        event_kind: "evidence".to_string(),
                        payload: DecisionEventPayload {
                            summary: format!("cites {key}"),
                        },
                        evidence_id: evidence_id.map(str::to_string),
                        recorded_at: 10,
                    },
                )?;
            }
            Ok(String::new())
        })
        .unwrap();
}

fn cite(store: &KernelStore, key: &str, digest: char, evidence_id: &str) {
    cite_all(store, "decision-1", key, digest, &[Some(evidence_id)]);
}

/// The evidence a decision cites, itself or through its events: most recently cited first, deduplicated, bounded, as of the snapshot read, with each row's liveness; a decision unknown at the snapshot cites nothing and an unrelated decision's citations are not its own.
#[test]
fn linked_decision_evidence_is_the_decisions_own_citations_newest_first_and_bounded() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let budget = kernel::applicability::EvalBudget::unbounded();
    let linked = |requested: i64, max: usize| -> Vec<(String, bool)> {
        store
            .linked_decision_evidence_within_budget(
                "decision-object-1",
                requested,
                std::num::NonZeroUsize::new(max).unwrap(),
                &budget,
            )
            .unwrap()
            .into_iter()
            .map(|row| (row.evidence_id, row.live))
            .collect()
    };
    let before = store.tip().unwrap();
    let own = ingest_evidence(&store, "own", '1');
    store
        .commit(intent("decision-1", '2'), |envelope| {
            envelope.insert_decision(DecisionSpec {
                evidence_id: Some(own.clone()),
                ..decision(1)
            })?;
            envelope.insert_decision(decision(2))?;
            Ok(String::new())
        })
        .unwrap();
    assert!(linked(before, 8).is_empty(), "unknown at the snapshot");
    assert_eq!(linked(store.tip().unwrap(), 8), vec![(own.clone(), true)]);

    let first = ingest_evidence(&store, "first", '3');
    cite(&store, "first", '4', &first);
    let at_first = store.tip().unwrap();
    let second = ingest_evidence(&store, "second", '5');
    cite(&store, "second", '6', &second);
    // Citing the decision's own evidence again moves it to the front once.
    cite(&store, "own-again", '7', &own);
    let unrelated = ingest_evidence(&store, "unrelated", '8');
    cite_all(&store, "decision-2", "unrelated", '9', &[Some(&unrelated)]);
    // An event that cites nothing adds no row.
    cite_all(&store, "decision-1", "nothing", 'b', &[None]);
    let tip = store.tip().unwrap();
    assert_eq!(
        linked(tip, 8),
        vec![
            (own.clone(), true),
            (second.clone(), true),
            (first.clone(), true)
        ]
    );
    assert_eq!(
        linked(tip, 2),
        vec![(own.clone(), true), (second, true)],
        "the bound keeps the most recently cited"
    );
    assert_eq!(
        linked(at_first, 8),
        vec![(first.clone(), true), (own.clone(), true)],
        "a later citation is not visible at an earlier snapshot"
    );
    // A retired decision's evidence can retire too; its rows read as not live.
    store
        .commit(intent("retire", 'a'), |envelope| {
            envelope.retire_decision("decision-object-1")?;
            envelope.retire_evidence("evidence-object-first")?;
            Ok(String::new())
        })
        .unwrap();
    let retired = linked(store.tip().unwrap(), 8);
    assert!(retired.contains(&(first, false)), "{retired:?}");
    assert!(retired.contains(&(own, true)));
}

/// Two rows cited in one commit tie on their citation, and the bound keeps the lower evidence id; a decision with no evidence of its own reports only its events' citations.
#[test]
fn linked_decision_evidence_breaks_ties_by_evidence_id() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("decision-1", '1'), |envelope| {
            envelope.insert_decision(decision(1))?;
            Ok(String::new())
        })
        .unwrap();
    let b = ingest_evidence(&store, "b", '2');
    let a = ingest_evidence(&store, "a", '3');
    cite_all(&store, "decision-1", "both", '4', &[Some(&b), Some(&a)]);
    let linked = |max: usize| -> Vec<String> {
        store
            .linked_decision_evidence_within_budget(
                "decision-object-1",
                store.tip().unwrap(),
                std::num::NonZeroUsize::new(max).unwrap(),
                &kernel::applicability::EvalBudget::unbounded(),
            )
            .unwrap()
            .into_iter()
            .map(|row| row.evidence_id)
            .collect()
    };
    assert_eq!(linked(8), vec![a.clone(), b]);
    assert_eq!(linked(1), vec![a]);
}

/// The read examines only the decision's newest `LINKED_EVENT_WINDOW` × `max` events, evidence-free events included, so a citation just past that window is absent even when fewer than `max` rows return.
#[test]
fn linked_decision_evidence_reads_only_the_newest_event_window() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("decision-1", '1'), |envelope| {
            envelope.insert_decision(decision(1))?;
            Ok(String::new())
        })
        .unwrap();
    let max = std::num::NonZeroUsize::new(2).unwrap();
    let window = max.get() * kernel::LINKED_EVENT_WINDOW;
    let old = ingest_evidence(&store, "old", '2');
    cite(&store, "old", '3', &old);
    let recent = ingest_evidence(&store, "recent", '4');
    let mut newer = vec![None; window - 2];
    newer.push(Some(recent.as_str()));
    cite_all(&store, "decision-1", "newer", '5', &newer);
    let linked = || -> Vec<String> {
        store
            .linked_decision_evidence_within_budget(
                "decision-object-1",
                store.tip().unwrap(),
                max,
                &kernel::applicability::EvalBudget::unbounded(),
            )
            .unwrap()
            .into_iter()
            .map(|row| row.evidence_id)
            .collect()
    };
    assert_eq!(
        linked(),
        vec![recent.clone(), old],
        "the window's oldest event"
    );
    cite_all(&store, "decision-1", "one-more", '6', &[None]);
    assert_eq!(linked(), vec![recent], "one event past the window");
}

/// The batch read returns, in request order, what each decision's own read returns at the same snapshot: repeats, unknown ids, and an empty request included.
#[test]
fn linked_decisions_evidence_answers_each_decision_as_its_own_read_does() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let own = ingest_evidence(&store, "own", '1');
    store
        .commit(intent("decisions", '2'), |envelope| {
            envelope.insert_decision(DecisionSpec {
                evidence_id: Some(own.clone()),
                ..decision(1)
            })?;
            envelope.insert_decision(decision(2))?;
            Ok(String::new())
        })
        .unwrap();
    let first = ingest_evidence(&store, "first", '3');
    cite_all(&store, "decision-2", "first", '4', &[Some(&first)]);
    let at_first = store.tip().unwrap();
    let second = ingest_evidence(&store, "second", '5');
    cite_all(&store, "decision-1", "second", '6', &[Some(&second)]);
    let budget = kernel::applicability::EvalBudget::unbounded();
    let max = std::num::NonZeroUsize::new(8).unwrap();
    let ids = [
        "decision-object-2",
        "unknown",
        "decision-object-1",
        "decision-object-2",
    ];
    for requested in [at_first, store.tip().unwrap()] {
        let batch = store
            .linked_decisions_evidence_within_budget(&ids, requested, max, &budget)
            .unwrap();
        let single: Vec<_> = ids
            .iter()
            .map(|id| {
                store
                    .linked_decision_evidence_within_budget(id, requested, max, &budget)
                    .unwrap()
            })
            .collect();
        assert_eq!(batch, single);
    }
    assert_eq!(
        store
            .linked_decisions_evidence_within_budget(&ids, store.tip().unwrap(), max, &budget)
            .unwrap()[2]
            .iter()
            .map(|row| row.evidence_id.as_str())
            .collect::<Vec<_>>(),
        [second.as_str(), own.as_str()]
    );
    assert!(
        store
            .linked_decisions_evidence_within_budget(&[], store.tip().unwrap(), max, &budget)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        store.linked_decisions_evidence_within_budget(&ids, store.tip().unwrap() + 1, max, &budget),
        Err(KernelError::FutureSnapshot)
    );
}

/// The read agrees with the specified model at every snapshot and bound: walk the newest `LINKED_EVENT_WINDOW` × `max` events at or before the snapshot, keep each cited id at its latest citation with the decision's own evidence cited at its creation, and order by that citation newest first, ties by evidence id. Commits carry one to three events, so citations tie, and evidence repeats, so ids move to the front.
#[test]
fn linked_decision_evidence_matches_the_window_model_under_seeded_citations() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let pool: Vec<String> = (0..10)
        .map(|n| ingest_evidence(&store, &format!("pool-{n}"), '1'))
        .collect();
    store
        .commit(intent("decision-1", '2'), |envelope| {
            envelope.insert_decision(DecisionSpec {
                evidence_id: Some(pool[0].clone()),
                ..decision(1)
            })?;
            Ok(String::new())
        })
        .unwrap();
    let created = store.tip().unwrap();
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = move |bound: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % bound
    };
    // Every appended event as (commit sequence, cited evidence), oldest first.
    let mut events: Vec<(i64, Option<String>)> = Vec::new();
    let mut snapshots = vec![created];
    for commit in 0..40 {
        let cited: Vec<Option<&str>> = (0..=next(3))
            .map(|_| {
                let pick = next(12);
                (pick < 10).then(|| pool[usize::try_from(pick).unwrap()].as_str())
            })
            .collect();
        cite_all(
            &store,
            "decision-1",
            &format!("seeded-{commit}"),
            '3',
            &cited,
        );
        let tip = store.tip().unwrap();
        events.extend(cited.iter().map(|id| (tip, id.map(str::to_string))));
        snapshots.push(tip);
    }
    let budget = kernel::applicability::EvalBudget::unbounded();
    for &requested in &snapshots {
        for max in [1usize, 2, 3, 8] {
            let mut cited: Vec<(String, i64)> = vec![(pool[0].clone(), created)];
            for (at, id) in events
                .iter()
                .rev()
                .filter(|(at, _)| *at <= requested)
                .take(max * kernel::LINKED_EVENT_WINDOW)
            {
                let Some(id) = id else { continue };
                match cited.iter_mut().find(|(known, _)| known == id) {
                    Some(entry) => entry.1 = entry.1.max(*at),
                    None => cited.push((id.clone(), *at)),
                }
            }
            cited.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
            cited.truncate(max);
            let expected: Vec<(String, bool)> =
                cited.into_iter().map(|(id, _)| (id, true)).collect();
            let actual: Vec<(String, bool)> = store
                .linked_decision_evidence_within_budget(
                    "decision-object-1",
                    requested,
                    std::num::NonZeroUsize::new(max).unwrap(),
                    &budget,
                )
                .unwrap()
                .into_iter()
                .map(|row| (row.evidence_id, row.live))
                .collect();
            assert_eq!(actual, expected, "snapshot {requested}, max {max}");
        }
    }
}

fn branch_scope(scope_id: &str) -> kernel::ScopeSpec {
    kernel::ScopeSpec {
        scope_id: scope_id.to_string(),
        object_id: format!("{scope_id}-object"),
        domain_id: "domain".to_string(),
        source_kind: "fixture".to_string(),
        source_id: scope_id.to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
        terms: vec![kernel::ScopeTermSpec {
            dimension: "branch".to_string(),
            operator: "exact".to_string(),
            exact_value: Some(scope_id.to_string()),
            ..kernel::ScopeTermSpec::default()
        }],
    }
}

/// An evidence row is cited within a set of scopes when it is live and a live
/// decision, observation, or decision event (through its live decision) whose
/// scope the predicate accepts cites it. The predicate sees each citing scope
/// at most once, never an unscoped or retired citer's, and the walk stops at
/// the first accepted scope; a retired row and an unknown id are cited
/// nowhere.
#[test]
fn evidence_cited_in_offers_each_live_citing_scope_once_and_stops_at_the_first_accepted() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let evidence = ingest_evidence(&store, "cited", 'e');
    // The verdict and the scopes offered, in order, when `accepted` names the
    // only scope the predicate takes.
    let cited_in = |evidence_id: &str, accepted: Option<&str>| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let (_, seen) = store
            .preview(deadline, |preview| {
                let mut offered = Vec::new();
                let cited = preview.evidence_cited_in(evidence_id, |scope_id| {
                    offered.push(scope_id.to_string());
                    Ok(Some(scope_id) == accepted)
                })?;
                Ok((cited, offered))
            })
            .unwrap();
        seen
    };
    assert_eq!(cited_in(&evidence, None), (false, Vec::new()));
    assert_eq!(cited_in("evidence-unknown", None), (false, Vec::new()));

    store
        .commit(intent("citers", 'c'), |envelope| {
            for scope_id in ["scope-b", "scope-a", "scope-c", "scope-d"] {
                envelope.insert_scope(branch_scope(scope_id))?;
            }
            let citing = |index: i64, scope_id: Option<&str>, evidence_id: Option<&str>| {
                let mut spec = decision(index);
                spec.scope_id = scope_id.map(str::to_string);
                spec.evidence_id = evidence_id.map(str::to_string);
                spec
            };
            envelope.insert_decision(citing(1, Some("scope-b"), Some(&evidence)))?;
            envelope.insert_decision(citing(2, Some("scope-b"), Some(&evidence)))?;
            envelope.insert_decision(citing(3, None, Some(&evidence)))?;
            envelope.insert_decision(citing(4, Some("scope-c"), None))?;
            envelope.insert_decision(citing(5, Some("scope-d"), Some(&evidence)))?;
            let mut observed = observation(1, "decision-object-1");
            observed.scope_id = Some("scope-a".to_string());
            observed.evidence_id = Some(evidence.clone());
            envelope.insert_observation(observed)?;
            Ok(String::new())
        })
        .unwrap();
    cite_all(&store, "decision-4", "event", 'd', &[Some(&evidence)]);
    store
        .commit(intent("retire-citer", 'f'), |envelope| {
            envelope.retire_decision("decision-object-5")?;
            Ok(String::new())
        })
        .unwrap();
    let (cited, mut offered) = cited_in(&evidence, None);
    assert!(!cited);
    offered.sort();
    assert_eq!(offered, ["scope-a", "scope-b", "scope-c"]);
    for accepted in ["scope-a", "scope-b", "scope-c"] {
        let (cited, offered) = cited_in(&evidence, Some(accepted));
        assert!(cited, "{accepted}");
        assert_eq!(offered.last().map(String::as_str), Some(accepted));
        assert_eq!(
            offered
                .iter()
                .filter(|scope| scope.as_str() == accepted)
                .count(),
            1
        );
    }
    // A scope only a retired or uncited row names is never offered.
    assert!(!cited_in(&evidence, Some("scope-d")).0);

    // Evidence retires only once nothing live cites it.
    let retired = ingest_evidence(&store, "retired", '7');
    store
        .commit(intent("retire-evidence", '8'), |envelope| {
            envelope.retire_evidence("evidence-object-retired")?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(cited_in(&retired, None), (false, Vec::new()));
}

/// Artifact deletion invalidates an evidence row that live scoped decisions
/// still cite; the liveness read refuses it before any citer offers a scope.
#[test]
fn evidence_cited_in_refuses_a_deleted_evidence_row_that_live_decisions_still_cite() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let evidence = ingest_evidence(&store, "deleted", 'd');
    store
        .commit(intent("deleted-citer", 'c'), |envelope| {
            envelope.insert_scope(branch_scope("scope-own"))?;
            let mut spec = decision(1);
            spec.scope_id = Some("scope-own".to_string());
            spec.evidence_id = Some(evidence.clone());
            envelope.insert_decision(spec)?;
            Ok(String::new())
        })
        .unwrap();
    let cited_in = |evidence_id: &str| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let (_, seen) = store
            .preview(deadline, |preview| {
                let mut offered = Vec::new();
                let cited = preview.evidence_cited_in(evidence_id, |scope_id| {
                    offered.push(scope_id.to_string());
                    Ok(scope_id == "scope-own")
                })?;
                Ok((cited, offered))
            })
            .unwrap();
        seen
    };
    assert_eq!(cited_in(&evidence), (true, vec!["scope-own".to_string()]));

    store
        .delete_artifact(ArtifactDeletionRequest {
            intent: intent("delete-cited-evidence", 'f'),
            identity: ArtifactDeletionIdentity::EvidenceId(evidence.clone()),
            kind: ArtifactDeletionKind::Delete,
            operator_id: None,
            target_locator: None,
            reason: None,
            deleted_at: 42,
        })
        .unwrap();
    let connection = Connection::open_with_flags(
        directory.path().join("kernel.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let (evidence_retired, citer_live): (bool, bool) = connection
        .query_row(
            "SELECT (SELECT invalidated_commit_seq IS NOT NULL FROM evidence_meta WHERE evidence_id=?1),
                    (SELECT invalidated_commit_seq IS NULL FROM decisions WHERE evidence_id=?1)",
            [&evidence],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert!(evidence_retired && citer_live);
    assert_eq!(cited_in(&evidence), (false, Vec::new()));
}

/// `evidence_cited_in` agrees with a model of seeded citations for every
/// accepted scope set: the evidence is cited within the set exactly when a
/// live citer's scope is in it, each scope is offered at most once and only
/// when a live row cites the evidence under it, an accepted answer ends at the
/// first accepted scope, and a refused answer offered every citing scope.
/// Citers of one evidence row interleave in row order across scopes, kinds,
/// retirements, and unscoped rows, so a refused scope often precedes an
/// accepted one.
#[test]
fn evidence_cited_in_matches_the_citation_model_under_seeded_citers() {
    use std::collections::BTreeSet;

    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let scopes = ["scope-0", "scope-1", "scope-2", "scope-3"];
    let pool: Vec<String> = (0..6)
        .map(|n| ingest_evidence(&store, &format!("model-{n}"), '1'))
        .collect();
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = move |bound: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        usize::try_from(seed % bound).unwrap()
    };
    // Each live citing row as (evidence index, object id, scope), and each
    // decision's scope, so events and retirements can follow it.
    #[derive(Clone)]
    struct Citer {
        evidence: usize,
        owner: String,
        scope: Option<&'static str>,
    }
    let mut citers: Vec<Citer> = Vec::new();
    let mut decisions: Vec<(String, String, Option<&'static str>)> = Vec::new();
    store
        .commit(intent("model-scopes", '2'), |envelope| {
            for scope_id in scopes {
                envelope.insert_scope(branch_scope(scope_id))?;
            }
            envelope.insert_decision(decision(0))?;
            Ok(String::new())
        })
        .unwrap();
    for round in 0..24_i64 {
        let mut retired: Vec<String> = Vec::new();
        store
            .commit(intent(&format!("model-round-{round}"), '3'), |envelope| {
                for slot in 0..4_i64 {
                    let index = 1 + round * 4 + slot;
                    let scope = [
                        None,
                        Some(scopes[0]),
                        Some(scopes[1]),
                        Some(scopes[2]),
                        Some(scopes[3]),
                    ][next(5)];
                    let evidence = next(pool.len() as u64 + 1);
                    let cited = pool.get(evidence).cloned();
                    match next(3) {
                        0 => {
                            let mut spec = decision(index);
                            spec.scope_id = scope.map(str::to_string);
                            spec.evidence_id = cited.clone();
                            envelope.insert_decision(spec)?;
                            let object_id = format!("decision-object-{index}");
                            if cited.is_some() {
                                citers.push(Citer {
                                    evidence,
                                    owner: object_id.clone(),
                                    scope,
                                });
                            }
                            decisions.push((format!("decision-{index}"), object_id, scope));
                        }
                        1 => {
                            let mut spec = observation(index, "decision-object-0");
                            spec.scope_id = scope.map(str::to_string);
                            spec.evidence_id = cited.clone();
                            envelope.insert_observation(spec)?;
                            if cited.is_some() {
                                citers.push(Citer {
                                    evidence,
                                    owner: format!("observation-object-{index}"),
                                    scope,
                                });
                            }
                        }
                        _ if !decisions.is_empty() && cited.is_some() => {
                            let (decision_id, object_id, scope) =
                                decisions[next(decisions.len() as u64)].clone();
                            envelope.append_decision_event(
                                &decision_id,
                                DecisionEventSpec {
                                    event_kind: "evidence".to_string(),
                                    payload: DecisionEventPayload {
                                        summary: format!("model event {index}"),
                                    },
                                    evidence_id: cited.clone(),
                                    recorded_at: index,
                                },
                            )?;
                            citers.push(Citer {
                                evidence,
                                owner: object_id,
                                scope,
                            });
                        }
                        _ => {}
                    }
                }
                if round % 3 == 2 && !citers.is_empty() {
                    let owner = citers[next(citers.len() as u64)].owner.clone();
                    if owner.starts_with("decision-object-") {
                        envelope.retire_decision(&owner)?;
                        decisions.retain(|(_, object_id, _)| *object_id != owner);
                    } else {
                        envelope.retire_observation(&owner)?;
                    }
                    retired.push(owner);
                }
                Ok(String::new())
            })
            .unwrap();
        citers.retain(|citer| !retired.contains(&citer.owner));
    }

    let deadline = || std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut accepted_answers = 0;
    for (evidence, evidence_id) in pool.iter().enumerate() {
        let citing: BTreeSet<&str> = citers
            .iter()
            .filter(|citer| citer.evidence == evidence)
            .filter_map(|citer| citer.scope)
            .collect();
        for mask in 0..(1_u32 << scopes.len()) {
            let accepted: BTreeSet<&str> = scopes
                .iter()
                .enumerate()
                .filter(|(bit, _)| mask & (1 << bit) != 0)
                .map(|(_, scope)| *scope)
                .collect();
            let (_, (cited, offered)) = store
                .preview(deadline(), |preview| {
                    let mut offered: Vec<String> = Vec::new();
                    let cited = preview.evidence_cited_in(evidence_id, |scope_id| {
                        offered.push(scope_id.to_string());
                        Ok(accepted.contains(scope_id))
                    })?;
                    Ok((cited, offered))
                })
                .unwrap();
            let case = format!("evidence {evidence}, accepted {accepted:?}, offered {offered:?}");
            assert_eq!(cited, !citing.is_disjoint(&accepted), "{case}");
            let distinct: BTreeSet<&str> = offered.iter().map(String::as_str).collect();
            assert_eq!(distinct.len(), offered.len(), "{case}");
            assert!(distinct.is_subset(&citing), "{case}");
            let (last, earlier) = match offered.split_last() {
                Some((last, earlier)) => (Some(last.as_str()), earlier),
                None => (None, &[][..]),
            };
            assert!(
                earlier
                    .iter()
                    .all(|scope| !accepted.contains(scope.as_str())),
                "{case}"
            );
            if cited {
                accepted_answers += 1;
                assert!(last.is_some_and(|scope| accepted.contains(scope)), "{case}");
            } else {
                assert_eq!(distinct, citing, "{case}");
            }
        }
    }
    assert!(accepted_answers > 0);
}

fn accepted_citation_steps(history: i64) -> u64 {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let evidence = ingest_evidence(&store, "history", 'e');
    let citing = |index: i64, scope_id: &str| {
        let mut spec = decision(index);
        spec.scope_id = Some(scope_id.to_string());
        spec.evidence_id = Some(evidence.clone());
        spec
    };
    store
        .commit(intent("history-citers", 'c'), |envelope| {
            for scope_id in ["scope-foreign", "scope-own"] {
                envelope.insert_scope(branch_scope(scope_id))?;
            }
            envelope.insert_decision(decision(0))?;
            for index in 1..=history {
                envelope.insert_decision(citing(index, "scope-own"))?;
                let mut observed = observation(index, "decision-object-0");
                observed.scope_id = Some("scope-own".to_string());
                observed.evidence_id = Some(evidence.clone());
                envelope.insert_observation(observed)?;
                envelope.insert_decision(citing(history + index, "scope-foreign"))?;
            }
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("history-retire", 'f'), |envelope| {
            for index in 1..=history {
                envelope.retire_decision(&format!("decision-object-{index}"))?;
                envelope.retire_observation(&format!("observation-object-{index}"))?;
            }
            envelope.insert_decision(citing(3 * history + 1, "scope-own"))?;
            Ok(String::new())
        })
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let (_, (steps, cited)) = store
        .preview(deadline, |preview| {
            preview.sqlite_steps_for_test(|envelope| {
                envelope.evidence_cited_in(&evidence, |scope_id| Ok(scope_id == "scope-own"))
            })
        })
        .unwrap();
    assert!(cited, "history {history}");
    steps
}

#[test]
fn an_accepted_evidence_check_costs_the_same_however_long_the_citation_history() {
    let short = accepted_citation_steps(1);
    let long = accepted_citation_steps(200);
    assert!(
        long <= short + short / 4,
        "a check over 200 retired and foreign citers took {long} SQLite steps; over 1, {short}"
    );
}

/// The check of an anchor ends at its first accepted citer, whatever number of rows names the anchor behind it.
#[test]
fn an_accepted_anchor_check_costs_the_same_however_many_rows_name_it() {
    let steps = |citers: i64| {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        seed_domain(&store);
        let laid = store.commit(intent("citers", 'c'), |envelope| {
            envelope.insert_scope(branch_scope("scope-own"))?;
            for index in 0..citers {
                let mut spec = decision(index);
                spec.scope_id = Some("scope-own".to_string());
                envelope.insert_decision(spec)?;
            }
            Ok(String::new())
        });
        laid.unwrap();
        let db = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        db.execute_batch("PRAGMA foreign_keys=OFF; UPDATE decisions SET anchor_id='a'")
            .unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let read = store.preview(deadline, |preview| {
            preview.sqlite_steps_for_test(|envelope| envelope.anchor_named_in("a", |_| Ok(true)))
        });
        let (_, (steps, named)) = read.unwrap();
        assert!(named);
        steps
    };
    assert_eq!(steps(1), steps(200));
}

/// The envelope read answers as the reader-side read does at the committed tip the envelope
/// extends: a decision retired before that tip and a decision inserted earlier in the same
/// envelope both read as absent.
#[test]
fn an_envelope_reads_the_decisions_live_at_the_tip_it_extends() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("decisions", '1'), |envelope| {
            envelope.insert_decision(decision(1))?;
            envelope.insert_decision(decision(2))?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("retire", '2'), |envelope| {
            Ok(envelope.retire_decision("decision-object-2")?.result_json())
        })
        .unwrap();
    let requested = [
        "decision-object-1".to_string(),
        "decision-object-2".to_string(),
        "decision-object-3".to_string(),
    ];
    let expected = store
        .decisions_for_objects_as_of(&requested, store.tip().unwrap())
        .unwrap();
    assert_eq!(
        expected
            .iter()
            .map(|row| row.object_id.as_str())
            .collect::<Vec<_>>(),
        ["decision-object-1"]
    );
    let mut read = None;
    store
        .commit(intent("read", '3'), |envelope| {
            envelope.insert_decision(decision(3))?;
            read = Some(envelope.decisions_for_objects(&requested)?);
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(read.unwrap(), expected);
}

/// The envelope read answers as the reader-side read does at the committed tip the envelope
/// extends: a citation made earlier in the same envelope is not yet visible.
#[test]
fn an_envelope_reads_the_decisions_cited_evidence_at_the_tip_it_extends() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let own = ingest_evidence(&store, "own", '1');
    store
        .commit(intent("decision-1", '2'), |envelope| {
            envelope.insert_decision(DecisionSpec {
                evidence_id: Some(own.clone()),
                ..decision(1)
            })?;
            Ok(String::new())
        })
        .unwrap();
    let first = ingest_evidence(&store, "first", '3');
    cite(&store, "first", '4', &first);
    let later = ingest_evidence(&store, "later", '5');
    let max = std::num::NonZeroUsize::new(8).unwrap();
    let expected = store
        .linked_decision_evidence_within_budget(
            "decision-object-1",
            store.tip().unwrap(),
            max,
            &kernel::applicability::EvalBudget::unbounded(),
        )
        .unwrap();
    assert_eq!(
        expected
            .iter()
            .map(|row| row.evidence_id.as_str())
            .collect::<Vec<_>>(),
        [first.as_str(), own.as_str()]
    );
    let mut read = None;
    store
        .commit(intent("read", '6'), |envelope| {
            envelope.append_decision_event(
                "decision-1",
                DecisionEventSpec {
                    event_kind: "cite".into(),
                    payload: DecisionEventPayload {
                        summary: "cites later".into(),
                    },
                    evidence_id: Some(later.clone()),
                    recorded_at: 1,
                },
            )?;
            read = Some(envelope.linked_decision_evidence("decision-object-1", max)?);
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(read.unwrap(), expected);
}

/// The lineage read and the commit-count read each take a pooled reader
/// under the budget's statement limit, so a budget that ends while a
/// statement runs ends the read with `Deadline`.
#[test]
fn the_budgeted_lineage_and_log_reads_each_take_a_limited_reader() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let budget = kernel::applicability::EvalBudget::new(
        Some(std::time::Instant::now() + std::time::Duration::from_secs(30)),
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
    );
    let limited = store.controlled_acquisitions_for_test();
    let (_, rows) = store
        .newest_decisions_on_lineage_within_budget(&budget, "assistant", "lineage")
        .unwrap();
    assert!(rows.is_empty());
    assert_eq!(store.controlled_acquisitions_for_test(), limited + 1);
    let count = store
        .commit_count_in_key_range_within_budget(&budget, "writer", ("a", "b"), 1)
        .unwrap();
    assert_eq!(count, 0);
    assert_eq!(store.controlled_acquisitions_for_test(), limited + 2);
}

/// The newest decisions of a source lineage are its decisions of the
/// greatest revisions, the greatest first, whether they are live, superseded
/// into a later revision, or retired. Another lineage, another source kind,
/// and an observation on the lineage leave them as they are, and two
/// decisions of one revision are both returned, in either order of writing.
#[test]
fn the_newest_decisions_of_a_lineage_are_the_ones_of_its_greatest_revisions() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let budget = kernel::applicability::EvalBudget::new(
        None,
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
    );
    let newest = |source_kind: &str, source_id: &str| {
        let (tip, rows) = store
            .newest_decisions_on_lineage_within_budget(&budget, source_kind, source_id)
            .unwrap();
        let rows: Vec<_> = rows
            .into_iter()
            .map(|row| {
                (
                    row.object_id,
                    row.source_revision,
                    row.invalidated_commit_seq,
                    row.superseded_by,
                )
            })
            .collect();
        (tip, rows)
    };
    let id = |index: i64| format!("decision-object-{index}");
    assert_eq!(newest("fixture", "decision").1, []);

    let seeded = store
        .commit(intent("seed", '1'), |envelope| {
            envelope.insert_decision(decision(2))?;
            envelope.insert_decision(decision(1))?;
            envelope.insert_decision(DecisionSpec {
                source_id: "other".to_string(),
                source_revision: 9,
                ..decision(5)
            })?;
            envelope.insert_observation(ObservationSpec {
                source_id: "decision".to_string(),
                source_revision: 99,
                ..observation(1, "decision-object-1")
            })?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        newest("fixture", "decision"),
        (
            seeded.commit_seq,
            vec![(id(2), 2, None, None), (id(1), 1, None, None)]
        )
    );
    assert_eq!(newest("fixture", "other").1, [(id(5), 9, None, None)]);
    assert_eq!(newest("another-kind", "decision").1, []);

    // A later revision that supersedes the newest one is the newest, and
    // its predecessor reads as superseded.
    let revised = store
        .commit(intent("revise", '2'), |envelope| {
            envelope.supersede_decision("decision-object-2", decision(3))?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        newest("fixture", "decision").1,
        [
            (id(3), 3, None, None),
            (id(2), 2, Some(revised.commit_seq), Some(id(3)))
        ]
    );

    // A retired newest revision stays the lineage's newest and reads as
    // retired.
    let retired = store
        .commit(intent("retire", '3'), |envelope| {
            envelope.retire_decision("decision-object-3")?;
            Ok(String::new())
        })
        .unwrap();
    let (tip, rows) = newest("fixture", "decision");
    assert_eq!(tip, retired.commit_seq);
    assert_eq!(rows[0], (id(3), 3, Some(retired.commit_seq), None));

    // Two decisions of the greatest revision are both returned, whichever
    // was written first.
    for (lineage, first, second) in [("tied-a", 7, 8), ("tied-b", 8, 7)] {
        let tied = |index: i64| DecisionSpec {
            decision_id: format!("{lineage}-{index}"),
            object_id: format!("{lineage}-object-{index}"),
            source_id: lineage.to_string(),
            source_revision: 4,
            ..decision(index)
        };
        store
            .commit(intent(lineage, '4'), |envelope| {
                envelope.insert_decision(tied(first))?;
                envelope.insert_decision(tied(second))?;
                Ok(String::new())
            })
            .unwrap();
        let rows = newest("fixture", lineage).1;
        let mut ids: Vec<&str> = rows.iter().map(|row| row.0.as_str()).collect();
        ids.sort_unstable();
        assert_eq!(
            ids,
            [format!("{lineage}-object-7"), format!("{lineage}-object-8")]
        );
        assert!(rows.iter().all(|row| row.1 == 4), "{rows:?}");
    }
}
