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
/// keeps. The read of one domain's decisions under a term serves the rows of the full read under that term
/// that are decisions of the domain, whether it reaches them by the commits of the decisions the scope
/// prefilter can keep or through the domain's index. The expected rows are listed by hand from the commits below.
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
    // budget of one byte ends each chunk at a commit; `min_rows` of six or fewer walks.
    assert_eq!(ids(&read(tip, "one", 100)), by_commits);
    let (budgeted, chunks) = read_within(tip, "one", 100, 1);
    // A chunk ends at each commit that holds a row, whose text passes the budget: those of `d-one-2`, of
    // `o-one-1`, of `d-ranged-1`, of `d-redacted-1`, and of `d-either-1`, the last commit with a row the statement
    // returns, which ends the read.
    assert_eq!(chunks, 5);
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

    // The read of one domain's decisions under a term serves the rows of the full read under that term that
    // are decisions of the domain, whichever way it reaches them. One more commit holds a decision of `one` in
    // `domain`, and in a second domain one of `one`, one of another project, two with no scope and one whose
    // scope has no project term.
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
    let newest = store.tip().unwrap();
    let domain_read = |requested: i64, domain_id: &str, value: &str| -> Vec<String> {
        let term = Some(ScopeTermFilter {
            dimension: Dimension::Project,
            value,
        });
        let visible = store
            .visible_domain_decisions_as_of_in_scope(
                Surface::ExplicitSearch,
                requested,
                domain_id,
                term,
            )
            .unwrap();
        // The same rows, whole, as the full read under the term keeps for the domain.
        let full: Vec<VisibleRow> = store
            .visible_as_of_in_scope(Surface::ExplicitSearch, requested, None, term)
            .unwrap()
            .rows
            .into_iter()
            .filter(|row| row.object.object_kind == "decision" && row.object.domain_id == domain_id)
            .collect();
        assert_eq!(visible.rows, full, "{domain_id} under {value}");
        ids(&visible.rows)
    };
    // Eight stored decisions can match `one` and six name no scope or a scope with no project term, of the 63
    // objects in `domain`: the read lists their commits. It serves no observation and not `e-one-1`, which
    // shares the newest commit and the scope and is of another domain.
    assert_eq!(
        domain_read(newest, "domain", "one"),
        [
            "d-branch-1",
            "d-either-1",
            "d-none-1",
            "d-none-2",
            "d-one-2",
            "d-one-3",
            "d-one-4",
            "d-ranged-1",
            "d-redacted-1"
        ]
    );
    // At the snapshot before its retirement `d-one-1` is served, and the newest commit's row is not.
    assert_eq!(
        domain_read(before_retirement, "domain", "one"),
        [
            "d-branch-1",
            "d-either-1",
            "d-none-1",
            "d-none-2",
            "d-one-1",
            "d-one-2",
            "d-one-3",
            "d-ranged-1",
            "d-redacted-1"
        ]
    );
    assert_eq!(
        domain_read(newest, "domain", "two"),
        [
            "d-branch-1",
            "d-none-1",
            "d-none-2",
            "d-ranged-1",
            "d-redacted-1",
            "d-two-1",
            "d-two-2",
            "d-two-3"
        ]
    );
    // The decisions `filler` keeps are more than half the domain's objects, so its read goes through the
    // domain's index.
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
    assert_eq!(domain_read(newest, "domain", "filler"), through_index);
    assert_eq!(
        domain_read(newest, "elsewhere", "one"),
        ["e-branch-1", "e-none-1", "e-none-2", "e-one-1"]
    );
    assert_eq!(
        domain_read(newest, "elsewhere", "solo"),
        ["e-branch-1", "e-none-1", "e-none-2", "e-solo-1"]
    );
    // More scopes can match `one` than a read lists, its four and 509 more: a chunk of the nine stored rows that
    // name one is read by their commits as before, each chunk of the read, and not by the walk, which would
    // serve the rows of no scope and fail on `d-none-2`.
    Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .execute_batch(
            "PRAGMA foreign_keys=OFF;
             WITH RECURSIVE numbered(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM numbered WHERE n<509)
             INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
             SELECT 'more-'||n,0,'project','exact','one' FROM numbered",
        )
        .unwrap();
    assert_eq!(ids(&read(tip, "one", 9)), by_commits);
    assert_eq!(read_within(tip, "one", 9, 1).1, 5);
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

/// Inserts a decision of `domain` under `scope_id` and admits it, inside `envelope`.
fn insert_admitted_decision(
    envelope: &mut kernel::Envelope<'_>,
    object: &str,
    scope_id: Option<&str>,
) -> Result<String, KernelError> {
    insert_admitted_decision_in(envelope, object, scope_id, "domain", false)
}

/// Admits `object` of `domain_id` as trusted local code: with `observed`, as code the host observed, which reaches
/// verified maturity and is served on every surface; otherwise as an event explicit search alone serves.
fn admit(
    envelope: &mut kernel::Envelope<'_>,
    object: &str,
    domain_id: &str,
    observed: bool,
    evidence_id: Option<String>,
) -> Result<(), KernelError> {
    use kernel::{AdmissionEvent, AdmissionRequest, EventKind, SourceClass, TaintClass};

    let trigger = format!("observation-{object}");
    if observed {
        envelope.insert_admission_observation_for_test(
            &trigger,
            "code_present",
            domain_id,
            "fixture",
            object,
            1,
        )?;
    }
    envelope.record_admission(AdmissionRequest {
        candidate_id: None,
        subject_object_id: Some(object.to_string()),
        source_class: Some(SourceClass::TrustedLocalCode),
        taint_class: Some(TaintClass::CurrentCode),
        event: AdmissionEvent {
            kind: if observed {
                EventKind::CodeObserved
            } else {
                EventKind::Other
            },
            trigger_object_id: observed.then_some(trigger),
            approval_object_id: None,
            evidence_id,
            reason: "fixture".to_string(),
        },
    })?;
    Ok(())
}

/// Inserts a decision of `domain_id` under `scope_id` and admits it as [`admit`] does, inside `envelope`.
fn insert_admitted_decision_in(
    envelope: &mut kernel::Envelope<'_>,
    object: &str,
    scope_id: Option<&str>,
    domain_id: &str,
    observed: bool,
) -> Result<String, KernelError> {
    use kernel::{DecisionPayload, DecisionSpec};

    envelope.insert_decision(DecisionSpec {
        decision_id: format!("decision-{object}"),
        object_id: object.to_string(),
        domain_id: domain_id.to_string(),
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
    admit(envelope, object, domain_id, observed, None)?;
    Ok(String::new())
}

/// Ingests an artifact registered as a decision of `domain_id`, a registry object of kind `decision` with no row
/// of `decisions`, and admits it as [`admit`] does.
fn ingest_decision_kind_artifact(
    store: &KernelStore,
    object: &str,
    domain_id: &str,
    observed: bool,
) {
    use sha2::{Digest, Sha256};

    let payload = format!("an artifact registered as the decision {object}").into_bytes();
    let mut ingest = intent(&format!("ingest-{object}"), '1');
    ingest.request_digest = format!("{:x}", Sha256::digest(&payload));
    let evidence_id = store
        .ingest_artifact(kernel::ArtifactIngestRequest {
            intent: ingest,
            payload,
            evidence_id: format!("evidence-{object}"),
            object_id: object.to_string(),
            object_kind: "decision".to_string(),
            domain_id: domain_id.to_string(),
            source_kind: "fixture".to_string(),
            source_id: object.to_string(),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: kernel::ProviderEgress::RemoteAllowed,
            provenance: Some(kernel::RepositoryProvenance {
                repository_id: "repo".to_string(),
                revision: "abc123".to_string(),
            }),
        })
        .unwrap()
        .evidence_id;
    store
        .commit(intent(&format!("admit-{object}"), '1'), |envelope| {
            admit(
                envelope,
                object,
                domain_id,
                observed,
                Some(evidence_id.clone()),
            )?;
            Ok(String::new())
        })
        .unwrap();
}

/// A scope with one exact project term.
fn project_scope(scope_id: &str, project: &str) -> ScopeSpec {
    ScopeSpec {
        scope_id: scope_id.to_string(),
        object_id: format!("scope-object-{scope_id}"),
        source_id: format!("scope-{scope_id}"),
        terms: vec![ScopeTermSpec {
            dimension: "project".to_string(),
            operator: "exact".to_string(),
            exact_value: Some(project.to_string()),
            ..ScopeTermSpec::default()
        }],
        ..scope(1)
    }
}

/// Both domain reads of `domain_id` under the project term `value`, which must agree: the ids they serve, or
/// the error.
fn domain_reads(
    store: &KernelStore,
    domain_id: &str,
    value: &str,
) -> Result<Vec<String>, KernelError> {
    use kernel::{Dimension, ScopeTermFilter, Surface};

    let term = Some(ScopeTermFilter {
        dimension: Dimension::Project,
        value,
    });
    let tip = store.tip().unwrap();
    let ids = |visible: kernel::VisibleAsOf| -> Vec<String> {
        assert_eq!((visible.known_as_of, visible.tip), (tip, tip));
        visible
            .rows
            .into_iter()
            .map(|row| row.object.object_id)
            .collect()
    };
    let plain = store
        .visible_domain_decisions_as_of_in_scope(Surface::ExplicitSearch, tip, domain_id, term)
        .map(ids);
    let budgeted = store
        .visible_domain_decisions_as_of_in_scope_within_budget(
            Surface::ExplicitSearch,
            tip,
            domain_id,
            term,
            &kernel::applicability::EvalBudget::unbounded(),
        )
        .map(ids);
    assert_eq!(
        plain.as_ref().map_err(|error| format!("{error:?}")),
        budgeted.as_ref().map_err(|error| format!("{error:?}")),
    );
    plain
}

/// A project set that is no JSON, in a scope no decision of the read names, fails a domain read only where a
/// decision of the domain reaches its scope test, as before the read listed the matching scopes ahead of its
/// statement: a domain with no decision is served empty, and a domain with a decision fails. A listing that
/// failed the read at once would fail the empty domain too.
#[test]
fn a_stored_set_that_is_no_json_fails_a_domain_read_only_where_a_decision_reaches_it() {
    use kernel::{Dimension, ScopeTermFilter, Surface};
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let mut set_scope = project_scope("set", "unused");
    set_scope.terms[0] = ScopeTermSpec {
        dimension: "project".to_string(),
        operator: "set".to_string(),
        set_values: Some(vec!["first".to_string(), "second".to_string()]),
        ..ScopeTermSpec::default()
    };
    store
        .commit(intent("rows", '1'), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "empty".to_string(),
                object_id: "empty-object".to_string(),
                name: "empty".to_string(),
                source_id: "empty".to_string(),
                ..domain()
            })?;
            envelope.insert_scope(project_scope("plain", "eidnara"))?;
            envelope.insert_scope(set_scope)?;
            insert_admitted_decision(envelope, "d-plain", Some("plain"))
        })
        .unwrap();
    assert_eq!(
        domain_reads(&store, "domain", "eidnara").unwrap(),
        ["d-plain"]
    );
    assert!(domain_reads(&store, "empty", "eidnara").unwrap().is_empty());
    // A set that is no JSON text, then one in SQLite's binary JSON nested 200,000 arrays deep, which SQLite
    // would render with no depth limit, and past the stack, if a statement passed it the stored bytes as they
    // are. Both answer a plain error wherever a read evaluates the set: the domain read's listing, which leaves
    // the read to the domain's index, the page read's listing, and the walk's own scan of the terms.
    for stored in [b"not json".to_vec(), nested_binary_set(200_000)] {
        let changed = Connection::open(directory.path().join("kernel.sqlite"))
            .unwrap()
            .execute(
                "UPDATE scope_term SET set_values=?1 WHERE scope_id='set'",
                [&stored],
            )
            .unwrap();
        assert_eq!(changed, 1);
        assert!(domain_reads(&store, "empty", "eidnara").unwrap().is_empty());
        assert!(domain_reads(&store, "domain", "eidnara").is_err());
        let tip = store.tip().unwrap();
        let term = Some(ScopeTermFilter {
            dimension: Dimension::Project,
            value: "eidnara",
        });
        // A first chunk lists the scopes for its rule; a continuation is told its form, the walk or the commits.
        for scope_commits in [None, Some(false), Some(true)] {
            let chunk = store.visible_chunk_as_of_in_scope(
                Surface::ExplicitSearch,
                tip,
                scope_commits.map(|_| kernel::ServingPosition {
                    created_commit_seq: tip,
                    object_id: "",
                }),
                8193,
                u64::MAX,
                term,
                scope_commits,
                None,
            );
            assert!(chunk.is_err(), "{scope_commits:?}");
        }
        let full = store.visible_as_of_in_scope(Surface::ExplicitSearch, tip, None, term);
        assert!(full.is_err());
    }
}

/// A stored set in SQLite's binary JSON: `depth` arrays, each the only element of the one around it. An element
/// is a header, whose low four bits give its type (11, an array) and whose high four bits give its payload size
/// or say how many bytes after the header give it, followed by the payload.
fn nested_binary_set(depth: usize) -> Vec<u8> {
    // Built from the innermost array outwards, each byte ahead of the bytes before it.
    let mut reversed = vec![0x0b];
    for _ in 1..depth {
        let size = u32::try_from(reversed.len()).unwrap();
        match size {
            0..=11 => reversed.push((size as u8) << 4 | 0x0b),
            12..=0xff => reversed.extend([size as u8, 0xcb]),
            0x100..=0xffff => reversed.extend([size as u8, (size >> 8) as u8, 0xdb]),
            _ => {
                reversed.extend(size.to_le_bytes());
                reversed.push(0xeb);
            }
        }
    }
    reversed.reverse();
    reversed
}

/// A stored scope id that is no UTF-8, of a matching scope whose one decision no surface serves, leaves the
/// reads by a scope's commits served, and the list of the matching scopes carries the id in the bytes SQLite
/// stores: the page rule counts that scope's stored decision. A list decoded as text on its way would fail
/// every such read of the project, and a list that replaced the bytes it could not decode would lose the
/// scope: the rule would count one stored row where the store holds two, and read a chunk of one by commits.
#[test]
fn a_matching_scope_id_that_is_no_utf8_keeps_its_bytes_and_leaves_the_scoped_reads_served() {
    use kernel::{Dimension, ScopeTermFilter, Surface};

    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("rows", '1'), |envelope| {
            envelope.insert_scope(project_scope("plain", "eidnara"))?;
            insert_admitted_decision(envelope, "d-plain", Some("plain"))
        })
        .unwrap();
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .pragma_update(None, "foreign_keys", "OFF")
        .unwrap();
    let changed = connection
        .execute(
            "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
             VALUES(CAST(x'6f727068616eff' AS TEXT),0,'project','exact','eidnara')",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);
    // A decision of that scope with no admission: stored, so the rules count it, and served on no surface.
    connection
        .execute_batch(
            "INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,source_id,
                 source_revision,created_commit_seq,sensitivity_class)
             VALUES('d-orphan','decision','domain','fixture','d-orphan',1,1,'normal');
             INSERT INTO decisions(decision_id,object_id,scope_id,decision_kind,decision_payload,
                 created_commit_seq,sensitivity_class)
             VALUES('decision-d-orphan','d-orphan',CAST(x'6f727068616eff' AS TEXT),'architecture',
                    x'7b7d',1,'normal');",
        )
        .unwrap();
    drop(connection);
    // The domain holds four objects and two stored decisions can match: both reads take the scope's commits.
    assert_eq!(
        domain_reads(&store, "domain", "eidnara").unwrap(),
        ["d-plain"]
    );
    let chunk = |min_rows: usize| {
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
    };
    // Two stored rows name a matching scope: a chunk of two is read by their commits, a chunk of one by the walk.
    for (min_rows, scope_commits) in [(2, true), (1, false)] {
        let chunk = chunk(min_rows);
        assert_eq!(chunk.scope_commits, scope_commits, "{min_rows}");
        assert_eq!(chunk.rows.len(), 1);
        assert_eq!(chunk.rows[0].row.object.object_id, "d-plain");
    }
}

/// A project term of the project's own scope that the statements cannot read as one (a dimension that is no
/// UTF-8) leaves that scope with no term on the dimension, and the domain read keeps its decisions, as the full
/// read does: a caller that looks the scope up then fails on it. A read by commits that listed the matching
/// scopes alone would answer without the project's decisions.
#[test]
fn a_domain_read_keeps_the_decisions_of_a_scope_whose_project_term_is_unreadable() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    store
        .commit(intent("rows", '1'), |envelope| {
            envelope.insert_scope(project_scope("own", "eidnara"))?;
            envelope.insert_scope(project_scope("alias", "eidnara"))?;
            envelope.insert_scope(project_scope("other", "other"))?;
            insert_admitted_decision(envelope, "d-own", Some("own"))?;
            insert_admitted_decision(envelope, "d-alias", Some("alias"))?;
            for index in 0..8 {
                insert_admitted_decision(envelope, &format!("d-other-{index}"), Some("other"))?;
            }
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        domain_reads(&store, "domain", "eidnara").unwrap(),
        ["d-alias", "d-own"]
    );
    let changed = Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE scope_term SET dimension=CAST(x'ff' AS TEXT) WHERE scope_id='own'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);
    // Two decisions the prefilter keeps, of 14 objects: the read lists their commits and serves both.
    assert_eq!(
        domain_reads(&store, "domain", "eidnara").unwrap(),
        ["d-alias", "d-own"]
    );
}

/// On generated stores the domain read under a term serves the rows of the full read under that term that are
/// decisions of the domain, whole and in the same order, at the tip and at an earlier snapshot, on both surfaces
/// and from both entries. The stores hold exact, set and range project terms, two scopes with no project term,
/// decisions with no scope, artifacts registered as decisions (registry objects of kind `decision` with no row
/// of `decisions`), two domains with decisions and one with none, retirements, corrections and a decision
/// event. Half the rows are admitted as observed code, so both surfaces serve rows; the test prints how many
/// served rows each surface compared and fails where a surface compared none. It counts the domain reads that
/// took a scope's commits and those through the index, and fails where either way was never taken, or the
/// commits never for the domain with no decision, which holds 64 scopes of another project to that end.
#[test]
fn a_domain_read_under_a_term_equals_the_full_read_restricted_to_the_domain() {
    use kernel::{
        DecisionEventPayload, DecisionEventSpec, Dimension, ScopeTermFilter, Surface, VisibleRow,
    };

    const SCOPES: [Option<&str>; 7] = [
        Some("a"),
        Some("b"),
        Some("either"),
        Some("ranged"),
        Some("branch"),
        Some("bare"),
        None,
    ];
    const SURFACES: [Surface; 2] = [Surface::ExplicitSearch, Surface::AutoInject];
    let mut compared = [0_usize; 2];
    // The domain reads by a scope's commits, those through the index, and the first kind of the domain `empty`.
    let mut ways = [0_usize; 3];
    let mut differing: Vec<String> = Vec::new();
    for seed in 0..10_u64 {
        // A linear congruential generator: the stores differ by seed and repeat exactly.
        let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15).wrapping_add(1);
        let mut next = |bound: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % bound
        };
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        seed_domain(&store);
        store
            .commit(intent("scopes", '1'), |envelope| {
                for domain_id in ["second", "empty"] {
                    envelope.insert_domain(DomainSpec {
                        domain_id: domain_id.to_string(),
                        object_id: format!("{domain_id}-object"),
                        name: domain_id.to_string(),
                        source_id: domain_id.to_string(),
                        ..domain()
                    })?;
                }
                envelope.insert_scope(project_scope("a", "a"))?;
                envelope.insert_scope(project_scope("b", "b"))?;
                let mut either = project_scope("either", "unused");
                either.terms[0] = ScopeTermSpec {
                    dimension: "project".to_string(),
                    operator: "set".to_string(),
                    set_values: Some(vec!["a".to_string(), "c".to_string()]),
                    ..ScopeTermSpec::default()
                };
                envelope.insert_scope(either)?;
                let mut ranged = project_scope("ranged", "unused");
                ranged.terms[0] = ScopeTermSpec {
                    dimension: "project".to_string(),
                    operator: "range".to_string(),
                    range_start: Some("a".to_string()),
                    range_end: Some("z".to_string()),
                    ..ScopeTermSpec::default()
                };
                envelope.insert_scope(ranged)?;
                let mut branch = project_scope("branch", "unused");
                branch.terms[0].dimension = "branch".to_string();
                envelope.insert_scope(branch)?;
                let mut bare = project_scope("bare", "unused");
                bare.terms[0].dimension = "region".to_string();
                envelope.insert_scope(bare)?;
                for spare in 0..64 {
                    let spare = project_scope(&format!("spare-{spare}"), "unused");
                    let domain_id = "empty".to_string();
                    envelope.insert_scope(ScopeSpec { domain_id, ..spare })?;
                }
                Ok(String::new())
            })
            .unwrap();
        // Commits of one to four decisions; the weights make `b` the common scope, so reads of `a` and `c` list
        // commits and reads of `b` go through the index.
        let mut live: Vec<String> = Vec::new();
        let mut earlier = store.tip().unwrap();
        let commits = 12 + next(8);
        for commit in 0..commits {
            let rows: Vec<(String, Option<&str>, bool, &str, bool)> = (0..1 + next(4))
                .map(|row| {
                    let scope = if next(3) == 0 {
                        SCOPES[next(7) as usize]
                    } else {
                        Some("b")
                    };
                    let domain_id = if next(3) == 0 { "second" } else { "domain" };
                    (
                        format!("d-{seed}-{commit}-{row}"),
                        scope,
                        next(4) == 0,
                        domain_id,
                        next(2) == 0,
                    )
                })
                .collect();
            store
                .commit(intent(&format!("rows-{commit}"), '1'), |envelope| {
                    for (object, scope_id, _, domain_id, observed) in &rows {
                        insert_admitted_decision_in(
                            envelope, object, *scope_id, domain_id, *observed,
                        )?;
                    }
                    Ok(String::new())
                })
                .unwrap();
            // A correction: in a later commit the decision is retired and a second one takes its place.
            let corrected: Vec<&(String, Option<&str>, bool, &str, bool)> =
                rows.iter().filter(|row| row.2).collect();
            if !corrected.is_empty() {
                store
                    .commit(intent(&format!("corrections-{commit}"), '1'), |envelope| {
                        for (object, scope_id, _, domain_id, observed) in &corrected {
                            envelope.retire_decision(object)?;
                            let moved = format!("{object}-second");
                            insert_admitted_decision_in(
                                envelope, &moved, *scope_id, domain_id, *observed,
                            )?;
                        }
                        Ok(String::new())
                    })
                    .unwrap();
            }
            live.extend(rows.into_iter().map(|(object, _, second, _, _)| {
                if second {
                    format!("{object}-second")
                } else {
                    object
                }
            }));
            // Two artifacts registered as decisions, each in a commit of its own: one before the earlier
            // snapshot and one after it, in either domain.
            if commit == commits / 3 || commit == commits - 2 {
                let domain_id = if next(2) == 0 { "second" } else { "domain" };
                let object = format!("artifact-{seed}-{commit}");
                ingest_decision_kind_artifact(&store, &object, domain_id, next(2) == 0);
            }
            if commit == commits / 2 {
                earlier = store.tip().unwrap();
            }
        }
        // A retirement in a commit of its own, then one commit with a decision event and a later decision.
        let retired = live.swap_remove(next(live.len() as u64) as usize);
        let noted = live[next(live.len() as u64) as usize].clone();
        store
            .commit(intent("retire", '1'), |envelope| {
                envelope.retire_decision(&retired)?;
                Ok(String::new())
            })
            .unwrap();
        store
            .commit(intent("event", '1'), |envelope| {
                envelope.append_decision_event(
                    &format!("decision-{noted}"),
                    DecisionEventSpec {
                        event_kind: "note".to_string(),
                        payload: DecisionEventPayload {
                            summary: "noted".to_string(),
                        },
                        evidence_id: None,
                        recorded_at: 1,
                    },
                )?;
                insert_admitted_decision(envelope, &format!("d-{seed}-last"), Some("a"))
            })
            .unwrap();
        let tip = store.tip().unwrap();
        let budget = kernel::applicability::EvalBudget::unbounded();
        for requested in [earlier, tip] {
            for (surface, compared) in SURFACES.into_iter().zip(&mut compared) {
                for value in ["a", "b", "c", "none"] {
                    let term = Some(ScopeTermFilter {
                        dimension: Dimension::Project,
                        value,
                    });
                    let full = store
                        .visible_as_of_in_scope(surface, requested, None, term)
                        .unwrap();
                    for domain_id in ["domain", "second", "empty"] {
                        let expected: Vec<&VisibleRow> = full
                            .rows
                            .iter()
                            .filter(|row| {
                                row.object.object_kind == "decision"
                                    && row.object.domain_id == domain_id
                            })
                            .collect();
                        let plain = store
                            .visible_domain_decisions_as_of_in_scope(
                                surface, requested, domain_id, term,
                            )
                            .unwrap();
                        let budgeted = store
                            .visible_domain_decisions_as_of_in_scope_within_budget(
                                surface, requested, domain_id, term, &budget,
                            )
                            .unwrap();
                        let by_commits = KernelStore::take_domain_reads_by_commits_for_test();
                        ways[0] += by_commits;
                        ways[1] += 2 - by_commits;
                        ways[2] += if domain_id == "empty" { by_commits } else { 0 };
                        *compared += expected.len();
                        let ids = |rows: &[&VisibleRow]| -> Vec<String> {
                            rows.iter()
                                .map(|row| row.object.object_id.clone())
                                .collect()
                        };
                        let served: Vec<&VisibleRow> = plain.rows.iter().collect();
                        if served != expected || plain != budgeted {
                            differing.push(format!(
                                "seed {seed}, {domain_id} under {value} at {requested} of {tip} on \
                                 {surface:?}: the domain read serves {:?}, the full read {:?}",
                                ids(&served),
                                ids(&expected)
                            ));
                        }
                    }
                }
            }
        }
    }
    let differ = differing.len();
    println!(
        "served rows compared on {SURFACES:?}: {compared:?}; comparisons that differ: {differ}; domain \
         reads by a scope's commits, through the index, and by commits of `empty`: {ways:?}"
    );
    assert!(differing.is_empty(), "{}", differing.join("\n"));
    assert!(compared.iter().all(|rows| *rows > 0), "{compared:?}");
    assert!(ways.iter().all(|reads| *reads > 0), "{ways:?}");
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
        scope.spawn(|| store.hold_readers_for_test(&held, std::time::Duration::from_secs(30)));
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
        // The deadline is 200ms. The bound was 2s against a holder of 3s, and a slow machine
        // crossed it. It is 15s against a holder of 30s: late, and still not the whole hold.
        assert!(
            started.elapsed() < std::time::Duration::from_secs(15),
            "a full reader pool holds the read past its deadline"
        );
    });
}

/// A route's lists of scopes hold for as long as the store's newest scope is the same one, since a scope's row and
/// its terms are written once, each by one insert of `scope.rs`, in the commit that creates the scope. So beside
/// those two no statement of the kernel's source outside test code inserts, updates, deletes or replaces a row of
/// the two tables, and neither name is handed to a function that writes a table it is given: a scope retired as a
/// decision is would leave the lists as they were. The planted lines are each found, and are not found in a test
/// module.
#[test]
fn no_kernel_source_changes_a_stored_scope() {
    const TABLES: [&str; 2] = ["scopes", "scope_term"];
    let changes = |file: &str, source: &str| {
        let mut production = String::new();
        let mut rest = source;
        while let Some((before, module)) = rest.split_once("\n#[cfg(test)]\nmod ") {
            production += before;
            // A declaration of a module in another file ends at its line, a body at its closing brace.
            let has_body = module
                .lines()
                .next()
                .is_some_and(|line| line.ends_with('{'));
            let end = if has_body { "\n}\n" } else { "\n" };
            rest = module.split_once(end).map_or("", |(_, after)| after);
        }
        production += rest;
        let mut found = Vec::new();
        for table in TABLES {
            // The name as a string of its own is an argument, and else a word of a statement.
            let text = production.replace(&format!("\"{table}\""), " ARGUMENT ");
            let words: Vec<&str> = text
                .split(|letter: char| !letter.is_alphanumeric() && letter != '_')
                .filter(|word| !word.is_empty())
                .collect();
            for (at, word) in words.iter().enumerate() {
                let before = &words[at.saturating_sub(3)..at];
                let changes = match *word {
                    "ARGUMENT" => {
                        file != "schema.rs"
                            && !before.ends_with(&["record", "self", "tx"])
                            && !before.ends_with(&["require_optional_live", "tx"])
                    }
                    word if word == table => {
                        [
                            "UPDATE", "REPLACE", "IGNORE", "ABORT", "FAIL", "ROLLBACK", "INTO",
                        ]
                        .contains(before.last().unwrap_or(&""))
                            || before.ends_with(&["DELETE", "FROM"])
                    }
                    "CONFLICT" => file == "scope.rs",
                    _ => false,
                };
                if changes {
                    found.push(format!("{file}: {} {table}", before.join(" ")));
                }
            }
        }
        found
    };
    let mut files = 0;
    let mut found = Vec::new();
    let mut pending = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            if path.is_dir() {
                pending.push(path);
            } else if name.ends_with(".rs") && !name.ends_with("_tests.rs") {
                files += 1;
                found.extend(changes(name, &std::fs::read_to_string(&path).unwrap()));
            }
        }
    }
    assert!(files > 20, "{files} files read");
    let inserts = TABLES.map(|table| format!("scope.rs: execute INSERT INTO {table}"));
    assert_eq!(found, inserts);
    // The function that inserts the terms, and its one call, in the insert of the scope.
    let source = include_str!("../src/scope.rs");
    assert_eq!(source.matches("insert_scope_terms(").count(), 2);
    for planted in [
        "tx.execute(\"UPDATE scopes\n SET superseded_by=?1\", [id])",
        "tx.execute(\"DELETE FROM scope_term WHERE scope_id=?1\", [id])",
        "tx.execute(\"INSERT INTO scope_term(scope_id) VALUES(?1)\", [id])",
        "invalidate(self.tx, self.commit_seq, \"scopes\", &object_id.text)?;",
        "self.retire_slice_object(object_id, \"scope\", \"scopes\")",
    ] {
        assert_eq!(changes("write.rs", planted).len(), 1, "{planted}");
        let module = format!("\n#[cfg(test)]\nmod tests {{\n    {planted}\n}}\n");
        assert_eq!(changes("write.rs", &module), Vec::<String>::new());
        let behind = format!("\n#[cfg(test)]\nmod tests;\n{planted}");
        assert_eq!(changes("write.rs", &behind).len(), 1, "{planted}");
    }
    // Once for each table.
    assert_eq!(changes("scope.rs", "ON CONFLICT DO UPDATE").len(), 2);
}

/// Commits the decisions `objects` of `domain_id` under `scope_id` and returns the commit.
fn decide(store: &KernelStore, domain_id: &str, scope_id: Option<&str>, objects: &[String]) -> i64 {
    store
        .commit(intent(&format!("decide-{}", objects[0]), '1'), |envelope| {
            for object in objects {
                insert_admitted_decision_in(envelope, object, scope_id, domain_id, false)?;
            }
            Ok(String::new())
        })
        .unwrap()
        .commit_seq
}

/// A store with the scopes `mine` and `other` and a second domain, for the payload scan.
fn store_to_scan(root: &std::path::Path) -> KernelStore {
    let store = KernelStore::open(root).unwrap();
    seed_domain(&store);
    store
        .commit(intent("scan-fixture", '1'), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "second".to_string(),
                object_id: "second-object".to_string(),
                name: "second".to_string(),
                source_id: "second".to_string(),
                ..domain()
            })?;
            envelope.insert_scope(project_scope("mine", "eidnara"))?;
            envelope.insert_scope(project_scope("other", "elsewhere"))?;
            Ok(String::new())
        })
        .unwrap();
    store
}

/// The payload scan hands over the decisions of its domain and scope alone, retired ones included, returns those
/// `accepts` takes, and after a commit reads the later commits' alone.
#[test]
fn a_payload_scan_reads_one_domain_and_scope_and_only_the_commits_after_its_start() {
    use kernel::applicability::EvalBudget;

    let directory = tempfile::tempdir().unwrap();
    let store = store_to_scan(directory.path());
    let names = |names: &[&str]| {
        names
            .iter()
            .map(|name| name.to_string())
            .collect::<Vec<_>>()
    };
    let first = decide(&store, "domain", Some("mine"), &names(&["one", "two"]));
    decide(&store, "domain", Some("other"), &names(&["foreign"]));
    decide(&store, "domain", None, &names(&["unscoped"]));
    decide(&store, "second", Some("mine"), &names(&["elsewhere"]));
    decide(&store, "domain", Some("mine"), &names(&["three"]));
    store
        .commit(intent("retire-one", '1'), |envelope| {
            envelope.retire_decision("one")?;
            Ok(String::new())
        })
        .unwrap();
    let scan = |after: i64, through: i64| {
        let mut read = Vec::new();
        let scan = store
            .scan_decision_payloads(
                "domain",
                "mine",
                (after, through),
                &EvalBudget::unbounded(),
                std::time::Duration::from_secs(60),
                |payload| {
                    let payload: serde_json::Value = serde_json::from_slice(payload).unwrap();
                    let summary = payload["summary"].as_str().unwrap().to_string();
                    read.push(summary.clone());
                    summary.starts_with('t')
                },
            )
            .unwrap();
        assert!(scan.complete);
        read.sort();
        let mut found = scan.object_ids;
        found.sort();
        (read, found)
    };
    let tip = store.tip().unwrap();
    assert_eq!(
        scan(0, tip),
        (names(&["one", "three", "two"]), names(&["three", "two"]))
    );
    assert_eq!(scan(first, tip), (names(&["three"]), names(&["three"])));
    assert_eq!(scan(0, first), (names(&["one", "two"]), names(&["two"])));
    assert_eq!(scan(first, tip - 2), (vec![], vec![]));
    assert_eq!(scan(tip, i64::MAX), (vec![], vec![]));
}

/// The scan ends inside its statement once its own time has passed, with what it had accepted, and gives its reader
/// back. What the caller's budget ends, a wait for a reader or the scan itself, is an error and no scan that was
/// too long.
#[test]
fn a_payload_scan_ends_at_its_own_time_or_fails_at_the_callers() {
    use kernel::applicability::EvalBudget;
    use std::time::{Duration, Instant};

    const ROWS: usize = 2_000;
    let directory = tempfile::tempdir().unwrap();
    let store = store_to_scan(directory.path());
    let objects: Vec<String> = (0..ROWS).map(|index| format!("row-{index}")).collect();
    for chunk in objects.chunks(250) {
        decide(&store, "domain", Some("mine"), chunk);
    }
    let seen = std::cell::Cell::new(0);
    let scan = |wait: &EvalBudget, time: Duration, pause: Duration| {
        let mut read = 0;
        seen.set(0);
        store
            .scan_decision_payloads("domain", "mine", (0, i64::MAX), wait, time, |_| {
                if read == 0 {
                    std::thread::sleep(pause);
                }
                read += 1;
                seen.set(read);
                true
            })
            .map(|scan| {
                assert_eq!(scan.object_ids.len(), read);
                (scan.complete, read)
            })
    };
    let live = EvalBudget::unbounded();
    let (complete, read) =
        scan(&live, Duration::from_millis(50), Duration::from_millis(100)).unwrap();
    assert!(!complete && (1..ROWS).contains(&read), "{read} rows read");
    assert_eq!(scan(&live, Duration::ZERO, Duration::ZERO), Ok((false, 0)));
    let waited = store.with_readers_held_for_test(|| {
        let wait = EvalBudget::new(
            Some(Instant::now() + Duration::from_millis(50)),
            Default::default(),
        );
        scan(&wait, Duration::from_secs(60), Duration::ZERO)
    });
    assert_eq!(waited, Err(KernelError::Deadline));
    // The budget ends a scan whose own time is longer, also where the reader came late.
    let held = std::sync::Barrier::new(2);
    let late = std::thread::scope(|threads| {
        let holder =
            threads.spawn(|| store.hold_readers_for_test(&held, Duration::from_millis(100)));
        held.wait();
        let budget = EvalBudget::new(
            Some(Instant::now() + Duration::from_millis(200)),
            Default::default(),
        );
        let late = scan(&budget, Duration::from_secs(60), Duration::from_millis(200));
        holder.join().unwrap();
        late
    });
    assert_eq!(late, Err(KernelError::Deadline));
    assert!((1..ROWS).contains(&seen.get()), "{} rows read", seen.get());
    for _ in 0..4 {
        assert_eq!(
            scan(&live, Duration::from_secs(60), Duration::ZERO),
            Ok((true, ROWS))
        );
    }
}
