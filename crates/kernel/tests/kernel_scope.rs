#![cfg(feature = "test-support")]

use kernel::{
    CommitIntent, DomainSpec, KernelError, KernelStore, ScopeSpec, ScopeTermSpec, Sensitivity,
};
use rusqlite::{Connection, OpenFlags};

const SECRET: &str = "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678";

fn intent(key: &str, digest: char) -> CommitIntent {
    CommitIntent {
        producer: "kernel-scope-test".to_string(),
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

fn scope(source_revision: i64) -> ScopeSpec {
    ScopeSpec {
        scope_id: "scope".to_string(),
        object_id: "scope-object".to_string(),
        domain_id: "domain".to_string(),
        source_kind: "fixture".to_string(),
        source_id: "scope".to_string(),
        source_revision,
        sensitivity: Sensitivity::Normal,
        terms: vec![
            ScopeTermSpec {
                dimension: "branch".to_string(),
                operator: "exact".to_string(),
                exact_value: Some(format!("feature/{SECRET}")),
                ..ScopeTermSpec::default()
            },
            ScopeTermSpec {
                dimension: "project".to_string(),
                operator: "exact".to_string(),
                exact_value: Some("eidnara".to_string()),
                ..ScopeTermSpec::default()
            },
        ],
    }
}

fn seed_domain(store: &KernelStore) {
    store
        .commit(intent("domain", '0'), |envelope| {
            envelope.insert_domain(domain())?;
            Ok(String::new())
        })
        .unwrap();
}

#[test]
fn insert_scope_orders_terms_and_redacts_values() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("scope", '1'), |envelope| {
            Ok(envelope.insert_scope(scope(1))?.result_json())
        })
        .unwrap();

    let connection = Connection::open_with_flags(
        directory.path().join("kernel.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let terms = connection
        .prepare(
            "SELECT ordinal,dimension,operator,exact_value
             FROM scope_term ORDER BY ordinal",
        )
        .unwrap()
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    assert_eq!(terms.len(), 2);
    assert_eq!(terms[0].0, 0);
    assert_eq!(terms[1].0, 1);
    assert!(!terms[0].3.contains(SECRET));
    let field: String = connection
        .query_row(
            "SELECT field_name FROM durable_text_redactions
             WHERE owner_kind='scopes' AND owner_id='scope'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(field, "terms.0.exact_value");
}

#[test]
fn insert_scope_reports_missing_domain_and_duplicate_identity_as_typed_errors() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("scope", '2'), |envelope| {
            envelope.insert_scope(scope(1))?;
            Ok(String::new())
        })
        .unwrap();

    let duplicate = store
        .commit(intent("duplicate", '3'), |envelope| {
            envelope.insert_scope(scope(1))?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(duplicate, KernelError::Conflict);

    let missing = store
        .commit(intent("missing", '4'), |envelope| {
            let mut missing = scope(2);
            missing.scope_id = "missing-scope".to_string();
            missing.object_id = "missing-scope-object".to_string();
            missing.domain_id = "missing".to_string();
            envelope.insert_scope(missing)?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(missing, KernelError::NotFound);
}

#[test]
fn scope_terms_read_back_in_ordinal_order_with_redacted_values_as_placeholders() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("scope", '5'), |envelope| {
            assert_eq!(envelope.scope_terms("scope").unwrap(), None);
            let mut spec = scope(1);
            spec.terms.push(ScopeTermSpec {
                dimension: "environment".to_string(),
                operator: "set".to_string(),
                set_values: Some(vec!["prod".to_string(), "staging".to_string()]),
                ..ScopeTermSpec::default()
            });
            envelope.insert_scope(spec)?;
            assert_eq!(envelope.scope_terms("scope").unwrap().unwrap().len(), 3);
            Ok(String::new())
        })
        .unwrap();

    let terms = store.scope_terms("scope").unwrap();
    assert_eq!(terms.len(), 3);
    assert_eq!(terms[0].dimension, "branch");
    assert_eq!(terms[0].operator, "exact");
    let branch = terms[0].exact_value.as_deref().unwrap();
    assert!(!branch.contains(SECRET), "stored term leaks the secret");
    assert!(branch.starts_with("feature/"), "{branch}");
    assert_eq!(terms[1].dimension, "project");
    assert_eq!(terms[1].exact_value.as_deref(), Some("eidnara"));
    assert_eq!(
        terms[2].set_values.as_deref(),
        Some(&["prod".to_string(), "staging".to_string()][..])
    );
    assert_eq!(
        store.scope_terms("missing").unwrap_err(),
        KernelError::NotFound
    );
}

#[test]
fn a_swallowed_scope_insert_error_cannot_commit_an_orphan_registry_row() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("scope", '1'), |envelope| {
            envelope.insert_scope(scope(1))?;
            Ok(String::new())
        })
        .unwrap();

    // The registry row for the new object id is written before the `scopes`
    // insert fails on its reused primary key.
    let mut duplicate = scope(2);
    duplicate.object_id = "scope-object-2".to_string();
    let error = store
        .commit(intent("swallow", '2'), |envelope| {
            let _ = envelope.insert_scope(duplicate);
            Ok("swallowed".to_string())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::Conflict);

    let connection = Connection::open_with_flags(
        directory.path().join("kernel.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let orphan_rows: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM object_registry WHERE object_id='scope-object-2'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        orphan_rows, 0,
        "a swallowed failure committed a registry row"
    );
    let commits: i64 = connection
        .query_row("SELECT COUNT(*) FROM commit_log", [], |row| row.get(0))
        .unwrap();
    assert_eq!(commits, 2);
}

#[test]
fn a_scope_filter_keeps_rows_whose_redacted_term_the_algebra_reports_uncertain() {
    use kernel::{
        AdmissionEvent, AdmissionRequest, DecisionPayload, DecisionSpec, Dimension, EventKind,
        ScopeTermFilter, SourceClass, Surface, TaintClass,
    };

    fn scope_on(index: i64, dimension: &str, value: &str) -> ScopeSpec {
        ScopeSpec {
            scope_id: format!("scope-{index}"),
            object_id: format!("scope-object-{index}"),
            domain_id: "domain".to_string(),
            source_kind: "fixture".to_string(),
            source_id: format!("scope-{index}"),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
            terms: vec![ScopeTermSpec {
                dimension: dimension.to_string(),
                operator: "exact".to_string(),
                exact_value: Some(value.to_string()),
                ..ScopeTermSpec::default()
            }],
        }
    }

    fn decision_in(index: i64) -> DecisionSpec {
        DecisionSpec {
            decision_id: format!("decision-{index}"),
            object_id: format!("decision-object-{index}"),
            domain_id: "domain".to_string(),
            proposition_id: None,
            scope_id: Some(format!("scope-{index}")),
            anchor_id: None,
            evidence_id: None,
            decision_kind: "architecture".to_string(),
            payload: DecisionPayload {
                summary: format!("decision {index}"),
                rationale: format!("because {index}"),
            },
            source_kind: "fixture".to_string(),
            source_id: format!("decision-{index}"),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
        }
    }

    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    // Scope 1 names the served branch, scope 2 names another branch, scope 3's
    // branch is stored as a redaction placeholder the algebra cannot judge, and
    // scope 4 constrains a different dimension, which the algebra treats as
    // matching every branch.
    let scopes = [
        (1, "branch", "main".to_string()),
        (2, "branch", "release".to_string()),
        (3, "branch", format!("feature/{SECRET}")),
        (4, "project", "eidnara".to_string()),
    ];
    for (index, dimension, value) in &scopes {
        store
            .commit(intent(&format!("scope-{index}"), '1'), |envelope| {
                envelope.insert_scope(scope_on(*index, dimension, value))?;
                envelope.insert_decision(decision_in(*index))?;
                envelope.record_admission(AdmissionRequest {
                    candidate_id: None,
                    subject_object_id: Some(format!("decision-object-{index}")),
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
    }
    let tip = store.tip().unwrap();
    let unfiltered = store
        .visible_as_of_in_scope(Surface::ExplicitSearch, tip, None, None)
        .unwrap();
    assert_eq!(
        unfiltered.rows.len(),
        4,
        "every decision serves before filtering"
    );

    let served = store
        .visible_as_of_in_scope(
            Surface::ExplicitSearch,
            tip,
            None,
            Some(ScopeTermFilter {
                dimension: Dimension::Branch,
                value: "main",
            }),
        )
        .unwrap();
    let mut scopes = served
        .rows
        .iter()
        .map(|row| row.scope_id.clone().unwrap())
        .collect::<Vec<_>>();
    scopes.sort_unstable();
    assert_eq!(
        scopes,
        ["scope-1", "scope-3", "scope-4"],
        "the filter must keep the matching branch, the redacted one, and the scope with no branch term, and drop the other branch"
    );

    // A caller may hand back a value it read from a stored scope, which is the
    // placeholder redaction left there. Such a value is one the algebra reports
    // `Uncertain` against every exact or set term, so the prefilter keeps every
    // branch-constrained scope for the caller to judge rather than dropping the
    // ones it cannot equate with the placeholder.
    let redacted_value: String = rusqlite::Connection::open_with_flags(
        directory.path().join("kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
    .query_row(
        "SELECT exact_value FROM scope_term WHERE scope_id='scope-3'",
        [],
        |row| row.get(0),
    )
    .unwrap();
    assert_ne!(redacted_value, format!("feature/{SECRET}"));
    let served = store
        .visible_as_of_in_scope(
            Surface::ExplicitSearch,
            tip,
            None,
            Some(ScopeTermFilter {
                dimension: Dimension::Branch,
                value: &redacted_value,
            }),
        )
        .unwrap();
    let mut scopes = served
        .rows
        .iter()
        .map(|row| row.scope_id.clone().unwrap())
        .collect::<Vec<_>>();
    scopes.sort_unstable();
    assert_eq!(
        scopes,
        ["scope-1", "scope-2", "scope-3", "scope-4"],
        "a redacted filter value must not narrow the served set"
    );
}

/// A chunk read under a project term whose rows are at most the rows it asks for, and no more than the store's
/// other rows, is read by the commits of its scope, and serves, in serving order, every row whose scope can match
/// the term: a decision and an observation of an exact, a set,
/// a range and a redacted term, also inside a commit that another scope shares, after a position inside a
/// commit, within a payload budget that ends each chunk, and at a snapshot before the row's retirement. It
/// serves the rows of those scopes alone, from their commits. A chunk of fewer rows than those, and a scope
/// whose rows outnumber the rest of the store, are read by the walk, which serves every row the full read
/// keeps. The read of one domain's decisions under a term takes the commits of its scope where the stored
/// decisions of the scope are at most half the domain's objects, and serves the decisions of the matching scopes
/// that are of the domain; otherwise it reads the domain through its index and keeps every row the scope
/// prefilter keeps. The expected rows are listed by hand from the commits below.
#[test]
fn a_chunk_by_scope_commits_serves_every_row_whose_scope_can_match() {
    use kernel::{
        AdmissionEvent, AdmissionRequest, ChunkRow, DecisionPayload, DecisionSpec, Dimension,
        EventKind, ObservationPayload, ObservationSpec, ScopeTermFilter, ServingPosition,
        SourceClass, Surface, TaintClass, VisibleRow,
    };

    fn scope_with(scope_id: &str, term: ScopeTermSpec) -> ScopeSpec {
        ScopeSpec {
            scope_id: scope_id.to_string(),
            object_id: format!("scope-object-{scope_id}"),
            domain_id: "domain".to_string(),
            source_kind: "fixture".to_string(),
            source_id: format!("scope-{scope_id}"),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
            terms: vec![term],
        }
    }
    fn exact(dimension: &str, value: &str) -> ScopeTermSpec {
        ScopeTermSpec {
            dimension: dimension.to_string(),
            operator: "exact".to_string(),
            exact_value: Some(value.to_string()),
            ..ScopeTermSpec::default()
        }
    }
    fn decision(object: &str, scope_id: Option<&str>) -> DecisionSpec {
        DecisionSpec {
            decision_id: format!("decision-{object}"),
            object_id: object.to_string(),
            domain_id: "domain".to_string(),
            proposition_id: None,
            scope_id: scope_id.map(str::to_string),
            anchor_id: None,
            evidence_id: None,
            decision_kind: "architecture".to_string(),
            payload: DecisionPayload {
                summary: format!("decision {object}"),
                rationale: format!("because {object}"),
            },
            source_kind: "fixture".to_string(),
            source_id: object.to_string(),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
        }
    }
    fn observation(object: &str, scope_id: &str) -> ObservationSpec {
        ObservationSpec {
            observation_id: format!("observation-{object}"),
            object_id: object.to_string(),
            domain_id: "domain".to_string(),
            proposition_id: None,
            scope_id: Some(scope_id.to_string()),
            anchor_id: None,
            evidence_id: None,
            observation_kind: "implementation".to_string(),
            payload: ObservationPayload {
                summary: format!("observed {object}"),
                classification: "implemented".to_string(),
                detail: None,
            },
            observed_at: 1,
            dependencies: Vec::new(),
            source_kind: "fixture".to_string(),
            source_id: object.to_string(),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
        }
    }
    fn admitted(object: &str) -> AdmissionRequest {
        AdmissionRequest {
            candidate_id: None,
            subject_object_id: Some(object.to_string()),
            source_class: Some(SourceClass::TrustedLocalCode),
            taint_class: Some(TaintClass::CurrentCode),
            event: AdmissionEvent {
                kind: EventKind::Other,
                trigger_object_id: None,
                approval_object_id: None,
                evidence_id: None,
                reason: "fixture".to_string(),
            },
        }
    }

    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("scopes", '1'), |envelope| {
            envelope.insert_scope(scope_with("one", exact("project", "one")))?;
            envelope.insert_scope(scope_with("two", exact("project", "two")))?;
            envelope.insert_scope(scope_with(
                "either",
                ScopeTermSpec {
                    dimension: "project".to_string(),
                    operator: "set".to_string(),
                    set_values: Some(vec!["one".to_string(), "three".to_string()]),
                    ..ScopeTermSpec::default()
                },
            ))?;
            envelope.insert_scope(scope_with("redacted", exact("project", SECRET)))?;
            envelope.insert_scope(scope_with(
                "ranged",
                ScopeTermSpec {
                    dimension: "project".to_string(),
                    operator: "range".to_string(),
                    range_start: Some("a".to_string()),
                    range_end: Some("z".to_string()),
                    ..ScopeTermSpec::default()
                },
            ))?;
            envelope.insert_scope(scope_with("branch", exact("branch", "main")))?;
            envelope.insert_scope(scope_with("filler", exact("project", "filler")))?;
            Ok(String::new())
        })
        .unwrap();
    // The rows of another project outnumber the rows of every other scope, so a read of one of those seeks its
    // commits, and a read of that project walks.
    for commit in 0..2 {
        store
            .commit(intent(&format!("filler-{commit}"), '1'), |envelope| {
                for index in 0..20 {
                    let object = format!("d-filler-{commit}-{index}");
                    envelope.insert_decision(decision(&object, Some("filler")))?;
                    envelope.record_admission(admitted(&object))?;
                }
                Ok(String::new())
            })
            .unwrap();
    }
    // Each inner list is one commit, oldest first: the object, its scope, and whether it is an observation.
    let commits: [&[(&str, Option<&str>, bool)]; 9] = [
        &[
            ("d-one-1", Some("one"), false),
            ("d-two-1", Some("two"), false),
        ],
        &[("d-two-2", Some("two"), false)],
        &[("d-none-1", None, false)],
        &[
            ("d-either-1", Some("either"), false),
            ("d-none-2", None, false),
        ],
        &[("d-redacted-1", Some("redacted"), false)],
        &[("d-ranged-1", Some("ranged"), false)],
        &[("d-branch-1", Some("branch"), false)],
        &[("o-one-1", Some("one"), true)],
        &[
            ("d-one-2", Some("one"), false),
            ("d-one-3", Some("one"), false),
        ],
    ];
    for (index, rows) in commits.iter().enumerate() {
        store
            .commit(intent(&format!("rows-{index}"), '1'), |envelope| {
                for (object, scope_id, is_observation) in rows.iter() {
                    if *is_observation {
                        envelope.insert_observation(observation(object, scope_id.unwrap()))?;
                    } else {
                        envelope.insert_decision(decision(object, *scope_id))?;
                    }
                    envelope.record_admission(admitted(object))?;
                }
                Ok(String::new())
            })
            .unwrap();
    }
    let before_retirement = store.tip().unwrap();
    store
        .commit(intent("retire", '1'), |envelope| {
            envelope.retire_decision("d-one-1")?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("newest", '1'), |envelope| {
            envelope.insert_decision(decision("d-two-3", Some("two")))?;
            envelope.record_admission(admitted("d-two-3"))?;
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();

    // Every row of the chunk reads under a project term, chunk after chunk from the last row served, each chunk
    // within `payload_budget`, and the number of chunks read.
    let read_within = |requested: i64, value: &str, min_rows: usize, payload_budget: u64| {
        let mut served: Vec<ChunkRow> = Vec::new();
        let mut scope_commits = None;
        for chunks in 1..=32 {
            let after = served.last().map(|entry| ServingPosition {
                created_commit_seq: entry.row.object.created_commit_seq,
                object_id: &entry.row.object.object_id,
            });
            let chunk = store
                .visible_chunk_as_of_in_scope(
                    Surface::ExplicitSearch,
                    requested,
                    after,
                    min_rows,
                    payload_budget,
                    Some(ScopeTermFilter {
                        dimension: Dimension::Project,
                        value,
                    }),
                    scope_commits,
                    None,
                )
                .unwrap();
            // A chunk that leaves rows unread holds a row to continue from.
            assert!(
                chunk.exhausted || !chunk.rows.is_empty(),
                "{value} {min_rows}"
            );
            scope_commits = Some(chunk.scope_commits);
            let exhausted = chunk.exhausted;
            served.extend(chunk.rows);
            if exhausted {
                return (served, chunks);
            }
        }
        panic!("{value} {min_rows} {payload_budget}: no exhausted chunk in 32")
    };
    let read = |requested: i64, value: &str, min_rows: usize| -> Vec<VisibleRow> {
        read_within(requested, value, min_rows, u64::MAX)
            .0
            .into_iter()
            .map(|entry| entry.row)
            .collect()
    };
    let ids = |rows: &[VisibleRow]| -> Vec<String> {
        rows.iter()
            .map(|row| row.object.object_id.clone())
            .collect()
    };
    // The rows of the full read under the same term, in object-id order.
    let full_read = |value: &str| -> Vec<String> {
        let mut rows = ids(&store
            .visible_as_of_in_scope(
                Surface::ExplicitSearch,
                tip,
                None,
                Some(ScopeTermFilter {
                    dimension: Dimension::Project,
                    value,
                }),
            )
            .unwrap()
            .rows);
        rows.sort();
        rows
    };
    let sorted = |mut rows: Vec<String>| {
        rows.sort();
        rows
    };

    // The walk includes unscoped rows and rows whose scope lacks a project term. The commit read returns the rows
    // of the matching scopes alone, and leaves out `d-none-2` beside `d-either-1`.
    let walked = [
        "d-one-2",
        "d-one-3",
        "o-one-1",
        "d-branch-1",
        "d-ranged-1",
        "d-redacted-1",
        "d-either-1",
        "d-none-2",
        "d-none-1",
    ];
    let by_commits = [
        "d-one-2",
        "d-one-3",
        "o-one-1",
        "d-ranged-1",
        "d-redacted-1",
        "d-either-1",
    ];
    // The full read keeps every row the scope prefilter keeps, whatever the chunk read leaves out.
    assert_eq!(
        full_read("one"),
        sorted(walked.map(str::to_string).to_vec())
    );
    // Seven candidate rows match the `one` scope lookup, so `min_rows >= 7` selects the commit read, also when a
    // payload budget of one byte ends each chunk at a commit; `min_rows` of six or fewer walks.
    assert_eq!(ids(&read(tip, "one", 100)), by_commits);
    let (budgeted, chunks) = read_within(tip, "one", 100, 1);
    // A chunk ends at each commit that holds a decision: those of `d-one-2`, of `o-one-1` and `d-ranged-1`, of
    // `d-redacted-1`, and of `d-either-1`, the last commit with a row the statement returns, which ends the read.
    assert_eq!(chunks, 4);
    assert_eq!(
        ids(&budgeted
            .into_iter()
            .map(|entry| entry.row)
            .collect::<Vec<_>>()),
        by_commits
    );
    assert_eq!(ids(&read(tip, "one", 7)), by_commits);
    for min_rows in [1, 2, 3, 6] {
        assert_eq!(
            ids(&read(tip, "one", min_rows)),
            walked,
            "min_rows {min_rows}"
        );
    }
    // Each row read by the commits, the observation among them, is the row the walk serves, decision included.
    let (walked_rows, _) = read_within(tip, "one", 1, u64::MAX);
    let (commit_rows, _) = read_within(tip, "one", 100, u64::MAX);
    assert_eq!(
        commit_rows,
        walked_rows
            .into_iter()
            .filter(|entry| by_commits.contains(&entry.row.object.object_id.as_str()))
            .collect::<Vec<ChunkRow>>()
    );
    // `two` names five decisions and no observation: `min_rows` 5 selects the commit read; `min_rows` 4 walks and
    // serves the rows with no scope and the `branch` row.
    assert_eq!(
        ids(&read(tip, "two", 5)),
        [
            "d-two-3",
            "d-ranged-1",
            "d-redacted-1",
            "d-two-2",
            "d-two-1"
        ]
    );
    assert_eq!(
        ids(&read(tip, "two", 4)),
        [
            "d-two-3",
            "d-branch-1",
            "d-ranged-1",
            "d-redacted-1",
            "d-none-2",
            "d-none-1",
            "d-two-2",
            "d-two-1"
        ]
    );
    // Before its retirement the snapshot holds `d-one-1`, the one row of its scope in its commit.
    assert_eq!(
        ids(&read(before_retirement, "one", 100)),
        [
            "d-one-2",
            "d-one-3",
            "o-one-1",
            "d-ranged-1",
            "d-redacted-1",
            "d-either-1",
            "d-one-1"
        ]
    );
    // A position inside a commit serves the rest of that commit and the older commits.
    let after = |object_id: &str| {
        let position = read(before_retirement, "one", 1)
            .into_iter()
            .find(|row| row.object.object_id == object_id)
            .unwrap();
        let chunk = store
            .visible_chunk_as_of_in_scope(
                Surface::ExplicitSearch,
                before_retirement,
                Some(ServingPosition {
                    created_commit_seq: position.object.created_commit_seq,
                    object_id,
                }),
                100,
                u64::MAX,
                Some(ScopeTermFilter {
                    dimension: Dimension::Project,
                    value: "one",
                }),
                None,
                None,
            )
            .unwrap();
        assert!(chunk.exhausted);
        chunk
            .rows
            .into_iter()
            .map(|entry| entry.row.object.object_id)
            .collect::<Vec<_>>()
    };
    assert_eq!(after("d-either-1"), ["d-one-1"]);
    assert_eq!(
        after("d-one-2"),
        by_commits[1..]
            .iter()
            .copied()
            .chain(["d-one-1"])
            .collect::<Vec<_>>()
    );
    // The scopes whose term can match each value, and the rows of those scopes in serving order, read by the
    // walk (`min_rows` 1) and by the commits (`min_rows` 100).
    let matching: [(&str, &[&str], &[&str]); 3] = [
        (
            "two",
            &["two", "ranged", "redacted"],
            &[
                "d-two-3",
                "d-ranged-1",
                "d-redacted-1",
                "d-two-2",
                "d-two-1",
            ],
        ),
        (
            "three",
            &["either", "ranged", "redacted"],
            &["d-ranged-1", "d-redacted-1", "d-either-1"],
        ),
        (
            "absent",
            &["ranged", "redacted"],
            &["d-ranged-1", "d-redacted-1"],
        ),
    ];
    for (value, scopes, expected) in matching {
        for min_rows in [1, 100] {
            let of_scope = |rows: Vec<VisibleRow>| -> Vec<String> {
                rows.into_iter()
                    .filter(|row| {
                        row.scope_id
                            .as_deref()
                            .is_some_and(|id| scopes.contains(&id))
                    })
                    .map(|row| row.object.object_id)
                    .collect()
            };
            assert_eq!(
                of_scope(read(tip, value, min_rows)),
                expected,
                "{value} min_rows {min_rows}"
            );
        }
    }
    // The 40 rows of `filler` outnumber the rest of the store, so its read walks and serves every row the full
    // read keeps: the 40, the two rows with no scope, and the `branch`, `ranged` and `redacted` rows.
    let filler = ids(&read(tip, "filler", 100));
    assert_eq!(filler.len(), 45);
    assert!(filler.contains(&"d-none-1".to_string()));
    assert_eq!(sorted(filler.clone()), full_read("filler"));
    // A first chunk decides by the rule alone: a hint to read by the commits, which only a continuation
    // inherits, leaves `filler`'s first chunk to the walk and its rows as above.
    let hinted = store
        .visible_chunk_as_of_in_scope(
            Surface::ExplicitSearch,
            tip,
            None,
            100,
            u64::MAX,
            Some(ScopeTermFilter {
                dimension: Dimension::Project,
                value: "filler",
            }),
            Some(true),
            None,
        )
        .unwrap();
    assert!(!hinted.scope_commits);
    assert!(hinted.exhausted);
    assert_eq!(
        hinted
            .rows
            .into_iter()
            .map(|entry| entry.row.object.object_id)
            .collect::<Vec<_>>(),
        filler
    );
    // A continuation takes the form it is passed, whatever the rule would choose at its bounds: after `d-one-2`,
    // a walk passed where the rule reads by the commits serves the walk's rows, and the commits passed where the
    // rule walks, at three rows, serve `d-ranged-1` where the walk serves `d-branch-1`.
    let d_one_2 = read(tip, "one", 1)
        .into_iter()
        .find(|row| row.object.object_id == "d-one-2")
        .unwrap();
    let continued = |min_rows: usize, form: Option<bool>| {
        let chunk = store
            .visible_chunk_as_of_in_scope(
                Surface::ExplicitSearch,
                tip,
                Some(ServingPosition {
                    created_commit_seq: d_one_2.object.created_commit_seq,
                    object_id: "d-one-2",
                }),
                min_rows,
                u64::MAX,
                Some(ScopeTermFilter {
                    dimension: Dimension::Project,
                    value: "one",
                }),
                form,
                None,
            )
            .unwrap();
        let rows = chunk
            .rows
            .into_iter()
            .map(|entry| entry.row.object.object_id)
            .collect::<Vec<_>>();
        (chunk.scope_commits, rows)
    };
    let owned = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
    assert_eq!(continued(100, Some(false)), (false, owned(&walked[1..])));
    assert_eq!(continued(100, None), (true, owned(&by_commits[1..])));
    assert_eq!(continued(3, None), (false, owned(&walked[1..4])));
    assert_eq!(continued(3, Some(true)), (true, owned(&by_commits[1..4])));

    // A commit's retired rows stand apart from its live ones in the statement's order: at the snapshot before
    // `d-one-1` is retired, the walk still serves it ahead of `d-two-1`, the live row of the same commit.
    let oldest: Vec<String> = store
        .visible_chunk_as_of_in_scope(
            Surface::ExplicitSearch,
            before_retirement,
            None,
            usize::MAX,
            u64::MAX,
            None,
            None,
            None,
        )
        .unwrap()
        .rows
        .into_iter()
        .map(|entry| entry.row.object.object_id)
        .filter(|id| id == "d-one-1" || id == "d-two-1")
        .collect();
    assert_eq!(oldest, ["d-one-1", "d-two-1"]);

    // The walk fails when it decodes `0xff` as UTF-8 in `d-none-2`'s `decision_kind`. The read by commits of
    // `one` serves its rows, though `d-none-2` shares the commit of `d-either-1`.
    let changed = Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE decisions SET decision_kind=CAST(x'ff' AS TEXT) WHERE object_id='d-none-2'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);
    assert!(
        store
            .visible_chunk_as_of_in_scope(
                Surface::ExplicitSearch,
                tip,
                None,
                usize::MAX,
                u64::MAX,
                None,
                None,
                None,
            )
            .is_err()
    );
    assert_eq!(ids(&read(tip, "one", 100)), by_commits);

    // The read of one domain's decisions, in object-id order, follows a rule of its own: by the scope's commits
    // where the stored decisions that name a matching scope are at most half the domain's objects. One more
    // commit holds a decision of `one` in `domain`, and in a second domain one of `one`, one of another project,
    // two with no scope and one whose scope has no project term.
    store
        .commit(intent("elsewhere", '1'), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "elsewhere".to_string(),
                object_id: "elsewhere-object".to_string(),
                name: "elsewhere".to_string(),
                source_id: "elsewhere".to_string(),
                ..domain()
            })?;
            envelope.insert_scope(scope_with("solo", exact("project", "solo")))?;
            for (object, scope_id) in [
                ("d-one-4", Some("one")),
                ("e-one-1", Some("one")),
                ("e-none-1", None),
                ("e-solo-1", Some("solo")),
                ("e-none-2", None),
                ("e-branch-1", Some("branch")),
            ] {
                let mut spec = decision(object, scope_id);
                if object.starts_with("e-") {
                    spec.domain_id = "elsewhere".to_string();
                }
                envelope.insert_decision(spec)?;
                envelope.record_admission(admitted(object))?;
            }
            Ok(String::new())
        })
        .unwrap();
    let domain_read = |requested: i64, domain_id: &str, value: Option<&str>| -> Vec<String> {
        let visible = store
            .visible_domain_decisions_as_of_in_scope(
                Surface::ExplicitSearch,
                requested,
                domain_id,
                value.map(|value| ScopeTermFilter {
                    dimension: Dimension::Project,
                    value,
                }),
            )
            .unwrap();
        ids(&visible.rows)
    };
    let newest = store.tip().unwrap();
    // Eight stored decisions name a scope that can match `one`, and `domain` holds 63 objects: the read lists
    // their commits and serves the live decisions of those scopes that are of the domain. It leaves out the
    // observation, the decisions with no scope or with no project term, and `e-one-1`, which shares the newest
    // commit and the scope and is of another domain.
    assert_eq!(
        domain_read(newest, "domain", Some("one")),
        [
            "d-either-1",
            "d-one-2",
            "d-one-3",
            "d-one-4",
            "d-ranged-1",
            "d-redacted-1"
        ]
    );
    // At the snapshot before its retirement `d-one-1` is served, and the newest commit's row is not.
    assert_eq!(
        domain_read(before_retirement, "domain", Some("one")),
        [
            "d-either-1",
            "d-one-1",
            "d-one-2",
            "d-one-3",
            "d-ranged-1",
            "d-redacted-1"
        ]
    );
    assert_eq!(
        domain_read(newest, "domain", Some("two")),
        [
            "d-ranged-1",
            "d-redacted-1",
            "d-two-1",
            "d-two-2",
            "d-two-3"
        ]
    );
    // The 42 decisions that can match `filler` are more than half the domain's objects, so its read goes
    // through the domain's index and keeps what the scope prefilter keeps: the decisions with no scope and the
    // one whose scope has no project term among them.
    let mut through_index: Vec<String> = (0..2)
        .flat_map(|commit| (0..20).map(move |index| format!("d-filler-{commit}-{index}")))
        .chain(
            [
                "d-branch-1",
                "d-none-1",
                "d-none-2",
                "d-ranged-1",
                "d-redacted-1",
            ]
            .map(str::to_string),
        )
        .collect();
    through_index.sort();
    assert_eq!(domain_read(newest, "domain", Some("filler")), through_index);
    // `elsewhere` holds six objects, so at most three stored decisions may name the scope. Eight can match `one`:
    // the read goes through the domain's index, which keeps the decisions with no scope and the one whose scope
    // has no project term. Three can match `solo`, its own and those of the range and of the redacted term: the
    // bound is inclusive, so the read lists their commits and leaves those decisions out.
    assert_eq!(
        domain_read(newest, "elsewhere", Some("one")),
        ["e-branch-1", "e-none-1", "e-none-2", "e-one-1"]
    );
    assert_eq!(domain_read(newest, "elsewhere", Some("solo")), ["e-solo-1"]);
    assert_eq!(
        domain_read(newest, "elsewhere", None),
        ["e-branch-1", "e-none-1", "e-none-2", "e-one-1", "e-solo-1"]
    );
    // The count is of the scope's stored decisions in every domain: a second decision of `solo`, in `domain`,
    // passes half of the six objects, and the read of `elsewhere` goes through the domain's index.
    store
        .commit(intent("d-solo-1", '1'), |envelope| {
            envelope.insert_decision(decision("d-solo-1", Some("solo")))?;
            envelope.record_admission(admitted("d-solo-1"))?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        domain_read(store.tip().unwrap(), "elsewhere", Some("solo")),
        ["e-branch-1", "e-none-1", "e-none-2", "e-solo-1"]
    );
}

/// A chunk checks the own scope it is passed, in its own read transaction: that scope with a stored `branch` set
/// that is no JSON fails the chunk under its project's term, the same chunk passed no own scope reads, and so do a
/// chunk under another project's term, which the scope's exact or set project term excludes, and an own scope the
/// store does not hold. A value that holds a redaction placeholder excludes no scope, as the scope filter keeps every
/// scope constrained on the dimension for it: the check decodes the scope whole, whether the project is stored as an
/// exact term or as a set.
#[test]
fn a_chunk_checks_the_own_scope_it_is_passed() {
    use kernel::{Dimension, ScopeTermFilter, Surface};

    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let mut set_scope = scope(1);
    set_scope.scope_id = "set-scope".to_string();
    set_scope.object_id = "set-scope-object".to_string();
    set_scope.source_id = "set-scope".to_string();
    set_scope.terms[1] = ScopeTermSpec {
        dimension: "project".to_string(),
        operator: "set".to_string(),
        set_values: Some(vec!["eidnara".to_string(), "other".to_string()]),
        ..ScopeTermSpec::default()
    };
    store
        .commit(intent("scope", '1'), |envelope| {
            envelope.insert_scope(scope(1))?;
            envelope.insert_scope(set_scope)?;
            Ok(String::new())
        })
        .unwrap();
    // The redactor stored the secret-bearing branch as a placeholder; that text is the placeholder value.
    let placeholder = store.scope_terms("scope").unwrap()[0]
        .exact_value
        .clone()
        .unwrap();
    assert!(!placeholder.contains(SECRET));
    assert_eq!(
        store.scope_terms("set-scope").unwrap()[1].set_values,
        Some(vec!["eidnara".to_string(), "other".to_string()])
    );
    let changed = Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE scope_term SET exact_value=NULL,set_values=CAST('not json' AS BLOB)
             WHERE dimension='branch'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 2);
    let chunk = |value: &str, own_scope: Option<&str>| {
        store
            .visible_chunk_as_of_in_scope(
                Surface::ExplicitSearch,
                store.tip().unwrap(),
                None,
                1,
                u64::MAX,
                Some(ScopeTermFilter {
                    dimension: Dimension::Project,
                    value,
                }),
                None,
                own_scope,
            )
            .map(|chunk| chunk.exhausted)
    };
    for own_scope in ["scope", "set-scope"] {
        for value in ["eidnara", placeholder.as_str()] {
            assert!(
                matches!(
                    chunk(value, Some(own_scope)),
                    Err(KernelError::CorruptCanonicalRow)
                ),
                "{own_scope} under {value}"
            );
            assert!(matches!(chunk(value, None), Ok(true)), "{value}");
        }
        assert!(
            matches!(chunk("another", Some(own_scope)), Ok(true)),
            "{own_scope}"
        );
    }
    assert!(matches!(
        chunk("other", Some("set-scope")),
        Err(KernelError::CorruptCanonicalRow)
    ));
    assert!(matches!(chunk("eidnara", Some("absent")), Ok(true)));
}

/// The read uses scope commits when both `count <= min_rows` and `count <= MAX(rowid) - count` hold, where
/// `count` counts matching rows and `MAX(rowid)` comes from `object_registry`. The rows are observations alone,
/// so the observation count's stop one row past `min_rows` decides the first bound.
#[test]
fn the_read_by_commits_takes_both_bounds_of_its_rule_inclusively() {
    use kernel::{Dimension, ObservationPayload, ObservationSpec, ScopeTermFilter, Surface};

    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("scope", '1'), |envelope| {
            envelope.insert_scope(scope(1))?;
            Ok(String::new())
        })
        .unwrap();
    let stored = || -> usize {
        let path = directory.path().join("kernel.sqlite");
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap()
            .query_row("SELECT MAX(rowid) FROM object_registry", [], |row| {
                row.get::<_, i64>(0)
            })
            .map(|rowid| usize::try_from(rowid).unwrap())
            .unwrap()
    };
    let observe = |index: usize| {
        store
            .commit(intent(&format!("observation-{index}"), '1'), |envelope| {
                envelope.insert_observation(ObservationSpec {
                    observation_id: format!("observation-{index}"),
                    object_id: format!("observation-object-{index}"),
                    domain_id: "domain".to_string(),
                    proposition_id: None,
                    scope_id: Some("scope".to_string()),
                    anchor_id: None,
                    evidence_id: None,
                    observation_kind: "implementation".to_string(),
                    payload: ObservationPayload {
                        summary: format!("observed {index}"),
                        classification: "implemented".to_string(),
                        detail: None,
                    },
                    observed_at: 1,
                    dependencies: Vec::new(),
                    source_kind: "fixture".to_string(),
                    source_id: format!("observation-{index}"),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                })?;
                Ok(String::new())
            })
            .unwrap();
    };
    let by_commits = |min_rows: usize| {
        store
            .visible_chunk_as_of_in_scope(
                Surface::ExplicitSearch,
                store.tip().unwrap(),
                None,
                min_rows,
                u64::MAX,
                Some(ScopeTermFilter {
                    dimension: Dimension::Project,
                    value: "eidnara",
                }),
                None,
                None,
            )
            .unwrap()
            .scope_commits
    };

    // As many observations of the scope as the store holds other rows: both bounds hold with equality.
    let others = stored();
    for index in 0..others {
        observe(index);
    }
    assert_eq!(stored(), 2 * others);
    assert!(by_commits(others));
    assert!(!by_commits(others - 1));
    // The extra observation makes `MAX(rowid) - count < count` while `min_rows == count`.
    observe(others);
    assert!(!by_commits(others + 1));
}

/// A domain read lists the commits of a scope however many decisions the scope stores, where they are at most
/// half the domain's objects. A project of 8,193 decisions, one more than a page's first chunk asks for, in a
/// domain of 16,390 objects is read by its commits, which leaves the domain's decision with no scope out; a rule
/// that stopped at a fixed number of the scope's decisions would read the domain through its index and keep it.
/// The bound is inclusive here too: the other project is read by its commits at exactly half the domain's
/// objects, and through the index one decision later.
#[test]
fn a_domain_read_lists_the_commits_of_a_scope_larger_than_a_page() {
    use kernel::{
        AdmissionEvent, AdmissionRequest, DecisionPayload, DecisionSpec, Dimension, EventKind,
        ScopeTermFilter, SourceClass, Surface, TaintClass,
    };

    const ROWS: usize = 8193;
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let project_scope = |project: &str, operator: &str| ScopeSpec {
        scope_id: project.to_string(),
        object_id: format!("scope-object-{project}"),
        source_id: format!("scope-{project}"),
        terms: vec![ScopeTermSpec {
            dimension: "project".to_string(),
            operator: operator.to_string(),
            exact_value: (operator == "exact").then(|| project.to_string()),
            range_start: (operator == "range").then(|| "a".to_string()),
            range_end: (operator == "range").then(|| "z".to_string()),
            ..ScopeTermSpec::default()
        }],
        ..scope(1)
    };
    store
        .commit(intent("scopes", '1'), |envelope| {
            envelope.insert_scope(project_scope("large", "exact"))?;
            envelope.insert_scope(project_scope("other", "exact"))?;
            envelope.insert_scope(project_scope("ranged", "range"))?;
            Ok(String::new())
        })
        .unwrap();
    let objects: Vec<(String, Option<&str>)> = [("large", ROWS), ("other", ROWS - 2)]
        .into_iter()
        .flat_map(|(project, rows)| {
            (0..rows).map(move |index| (format!("{project}-{index:05}"), Some(project)))
        })
        .chain([
            ("ranged-00000".to_string(), Some("ranged")),
            ("unscoped-00000".to_string(), None),
        ])
        .collect();
    let insert = |envelope: &mut kernel::Envelope<'_>, object: &str, scope_id: Option<&str>| {
        envelope.insert_decision(DecisionSpec {
            decision_id: format!("decision-{object}"),
            object_id: object.to_string(),
            domain_id: "domain".to_string(),
            proposition_id: None,
            scope_id: scope_id.map(str::to_string),
            anchor_id: None,
            evidence_id: None,
            decision_kind: "architecture".to_string(),
            payload: DecisionPayload {
                summary: object.to_string(),
                rationale: object.to_string(),
            },
            source_kind: "fixture".to_string(),
            source_id: object.to_string(),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
        })?;
        envelope.record_admission(AdmissionRequest {
            candidate_id: None,
            subject_object_id: Some(object.to_string()),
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
        Ok::<String, KernelError>(String::new())
    };
    for (commit, rows) in objects.chunks(1024).enumerate() {
        store
            .commit(intent(&format!("rows-{commit}"), '1'), |envelope| {
                for (object, scope_id) in rows {
                    insert(envelope, object, *scope_id)?;
                }
                Ok(String::new())
            })
            .unwrap();
    }
    let read = |value: &str| -> Vec<String> {
        store
            .visible_domain_decisions_as_of_in_scope(
                Surface::ExplicitSearch,
                store.tip().unwrap(),
                "domain",
                Some(ScopeTermFilter {
                    dimension: Dimension::Project,
                    value,
                }),
            )
            .unwrap()
            .rows
            .into_iter()
            .map(|row| row.object.object_id)
            .collect()
    };
    let of = |project: &str, rows: usize| -> Vec<String> {
        (0..rows)
            .map(|index| format!("{project}-{index:05}"))
            .collect()
    };
    // The domain holds its own object, three scopes and 16,386 decisions. 8,194 decisions can match `large`,
    // its own and the ranged one: twice that is 16,388, within the domain's 16,390 objects.
    let mut large = of("large", ROWS);
    large.push("ranged-00000".to_string());
    assert_eq!(read("large"), large);
    // 8,192 can match `other`, also at most half. Six more decisions of `other` make them 8,198 of 16,396
    // objects, half exactly, and the commits are still listed; a seventh passes half, and the read goes through
    // the domain's index, which keeps the decision with no scope.
    let mut other = of("other", ROWS - 2);
    other.push("ranged-00000".to_string());
    assert_eq!(read("other"), other);
    let add = |index: usize| {
        store
            .commit(intent(&format!("other-{index}"), '1'), |envelope| {
                insert(envelope, &format!("other-{index:05}"), Some("other"))
            })
            .unwrap();
    };
    (ROWS - 2..ROWS + 4).for_each(add);
    other = of("other", ROWS + 4);
    other.push("ranged-00000".to_string());
    assert_eq!(read("other"), other);
    add(ROWS + 4);
    other = of("other", ROWS + 5);
    other.extend(["ranged-00000".to_string(), "unscoped-00000".to_string()]);
    assert_eq!(read("other"), other);
}

#[test]
fn insert_scope_refuses_terms_the_scope_algebra_cannot_canonicalize() {
    use kernel::CanonicalScope;

    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);

    let unknown_dimension = ScopeTermSpec {
        dimension: "repository".to_string(),
        operator: "exact".to_string(),
        exact_value: Some("eidnara".to_string()),
        ..ScopeTermSpec::default()
    };
    let unknown_operator = ScopeTermSpec {
        dimension: "branch".to_string(),
        operator: "glob".to_string(),
        exact_value: Some("main".to_string()),
        ..ScopeTermSpec::default()
    };
    let duplicate_dimension = [
        ScopeTermSpec {
            dimension: "branch".to_string(),
            operator: "exact".to_string(),
            exact_value: Some("main".to_string()),
            ..ScopeTermSpec::default()
        },
        ScopeTermSpec {
            dimension: "branch".to_string(),
            operator: "exact".to_string(),
            exact_value: Some("release".to_string()),
            ..ScopeTermSpec::default()
        },
    ];
    for (label, terms) in [
        ("unknown dimension", vec![unknown_dimension]),
        ("unknown operator", vec![unknown_operator]),
        ("duplicate dimension", duplicate_dimension.to_vec()),
    ] {
        assert!(
            CanonicalScope::from_term_specs(&terms).is_err(),
            "{label}: the fixture must be one the algebra rejects"
        );
        let mut spec = scope(1);
        spec.terms = terms;
        let error = store
            .commit(intent(&format!("scope-{label}"), '7'), |envelope| {
                envelope.insert_scope(spec)?;
                Ok(String::new())
            })
            .unwrap_err();
        assert_eq!(error, KernelError::InvalidInput, "{label}");
    }
    assert_eq!(
        store.scope_terms("scope").unwrap_err(),
        KernelError::NotFound
    );

    // The redacted fixture still canonicalizes: its secret-bearing branch is
    // stored as a placeholder the algebra reads as uncertain.
    store
        .commit(intent("scope", '1'), |envelope| {
            envelope.insert_scope(scope(1))?;
            Ok(String::new())
        })
        .unwrap();
    let stored = store.scope_terms("scope").unwrap();
    assert!(CanonicalScope::from_term_specs(&stored).is_ok());
}

#[test]
fn the_budgeted_scope_read_answers_as_the_unbudgeted_one_and_stops_at_its_deadline() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("scope", '6'), |envelope| {
            envelope.insert_scope(scope(1))?;
            Ok(String::new())
        })
        .unwrap();
    let unbounded = kernel::applicability::EvalBudget::unbounded();
    assert_eq!(
        store
            .scope_terms_within_budget("scope", &unbounded)
            .unwrap(),
        Some(store.scope_terms("scope").unwrap())
    );
    assert_eq!(
        store
            .scope_terms_within_budget("missing", &unbounded)
            .unwrap(),
        None
    );
    let expired = kernel::applicability::EvalBudget::new(
        Some(std::time::Instant::now()),
        std::sync::Arc::default(),
    );
    assert_eq!(
        store.scope_terms_within_budget("scope", &expired),
        Err(KernelError::Deadline)
    );

    let held = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        scope.spawn(|| store.hold_readers_for_test(&held, std::time::Duration::from_secs(3)));
        held.wait();
        let started = std::time::Instant::now();
        let budget = kernel::applicability::EvalBudget::new(
            Some(started + std::time::Duration::from_millis(200)),
            std::sync::Arc::default(),
        );
        assert_eq!(
            store.scope_terms_within_budget("scope", &budget),
            Err(KernelError::Deadline)
        );
        assert!(
            started.elapsed() < std::time::Duration::from_secs(2),
            "a full reader pool holds the read past its deadline"
        );
    });
}
