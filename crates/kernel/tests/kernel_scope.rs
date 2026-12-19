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

/// A chunk read by the commits of a scope serves, in the full read's order, every row whose scope can match the
/// term: a decision and an observation of an exact, a set, a range and a redacted term, also inside a commit
/// that another scope shares, after a position inside a commit, and at a snapshot before the row's retirement.
/// It leaves out a commit that holds no such row, so a row with no scope and a row whose scope has no term on
/// the dimension are served only where they share a commit. A scope whose rows outnumber the rest of the store
/// is read by the walk, which serves the full read's rows. The read of one domain's decisions follows the same
/// rule. The expected rows are listed by hand from the commits below.
#[test]
fn a_chunk_by_scope_commits_serves_every_row_whose_scope_can_match() {
    use kernel::{
        AdmissionEvent, AdmissionRequest, DecisionPayload, DecisionSpec, Dimension, EventKind,
        ObservationPayload, ObservationSpec, ScopeTermFilter, ServingPosition, SourceClass,
        Surface, TaintClass, VisibleRow,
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
            envelope.insert_domain(DomainSpec {
                domain_id: "elsewhere".to_string(),
                object_id: "elsewhere-object".to_string(),
                name: "elsewhere".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "elsewhere".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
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
    // An object named `e-` is a decision of the domain `elsewhere`; every other row is of `domain`.
    let commits: [&[(&str, Option<&str>, bool)]; 10] = [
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
            ("e-two-1", Some("two"), false),
        ],
        &[("e-none-1", None, false)],
    ];
    for (index, rows) in commits.iter().enumerate() {
        store
            .commit(intent(&format!("rows-{index}"), '1'), |envelope| {
                for (object, scope_id, is_observation) in rows.iter() {
                    if *is_observation {
                        envelope.insert_observation(observation(object, scope_id.unwrap()))?;
                    } else {
                        let mut spec = decision(object, *scope_id);
                        if object.starts_with("e-") {
                            spec.domain_id = "elsewhere".to_string();
                        }
                        envelope.insert_decision(spec)?;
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

    // Every row of a read, chunk after chunk from the last row served, each chunk within `payload_budget`.
    let read_within =
        |by_commits: bool, requested: i64, value: &str, min_rows: usize, payload_budget: u64| {
            let term = ScopeTermFilter {
                dimension: Dimension::Project,
                value,
            };
            let mut served: Vec<VisibleRow> = Vec::new();
            loop {
                let after = served.last().map(|row| ServingPosition {
                    created_commit_seq: row.object.created_commit_seq,
                    object_id: &row.object.object_id,
                });
                let chunk = if by_commits {
                    store.visible_chunk_as_of_naming_scope(
                        Surface::ExplicitSearch,
                        requested,
                        after,
                        min_rows,
                        payload_budget,
                        term,
                    )
                } else {
                    store.visible_chunk_as_of_in_scope(
                        Surface::ExplicitSearch,
                        requested,
                        after,
                        min_rows,
                        payload_budget,
                        Some(term),
                    )
                }
                .unwrap();
                let exhausted = chunk.exhausted;
                served.extend(chunk.rows.into_iter().map(|entry| entry.row));
                if exhausted {
                    return served;
                }
            }
        };
    let read = |by_commits: bool, requested: i64, value: &str, min_rows: usize| {
        read_within(by_commits, requested, value, min_rows, u64::MAX)
    };
    let ids = |rows: &[VisibleRow]| -> Vec<String> {
        rows.iter()
            .map(|row| row.object.object_id.clone())
            .collect()
    };

    // The full read keeps the rows with no scope and the scope with no project term; the read by commits
    // serves them only from a commit a matching row shares, which `d-none-2` does.
    let full = [
        "e-none-1",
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
        "d-none-2",
    ];
    for min_rows in [1, 2, 3, 100] {
        assert_eq!(
            ids(&read(false, tip, "one", min_rows)),
            full,
            "min_rows {min_rows}"
        );
    }
    // Seven rows name a scope that can match `one`. A chunk they cannot fill is read by their commits, also
    // when a payload budget of one byte ends each chunk at its first commit; a chunk they can fill walks.
    assert_eq!(ids(&read(true, tip, "one", 100)), by_commits);
    assert_eq!(ids(&read_within(true, tip, "one", 100, 1)), by_commits);
    for min_rows in [1, 2, 3] {
        assert_eq!(
            ids(&read(true, tip, "one", min_rows)),
            full,
            "min_rows {min_rows}"
        );
    }
    // Before its retirement the snapshot holds `d-one-1`, the one row of its scope in its commit.
    assert_eq!(
        ids(&read(true, before_retirement, "one", 100)),
        [
            "d-one-2",
            "d-one-3",
            "o-one-1",
            "d-ranged-1",
            "d-redacted-1",
            "d-either-1",
            "d-none-2",
            "d-one-1"
        ]
    );
    // A position inside a commit serves the rest of that commit and the older commits.
    let after = |object_id: &str| {
        let position = read(false, before_retirement, "one", 100)
            .into_iter()
            .find(|row| row.object.object_id == object_id)
            .unwrap();
        let chunk = store
            .visible_chunk_as_of_naming_scope(
                Surface::ExplicitSearch,
                before_retirement,
                Some(ServingPosition {
                    created_commit_seq: position.object.created_commit_seq,
                    object_id,
                }),
                100,
                u64::MAX,
                ScopeTermFilter {
                    dimension: Dimension::Project,
                    value: "one",
                },
            )
            .unwrap();
        assert!(chunk.exhausted);
        chunk
            .rows
            .into_iter()
            .map(|entry| entry.row.object.object_id)
            .collect::<Vec<_>>()
    };
    assert_eq!(after("d-either-1"), ["d-none-2", "d-one-1"]);
    assert_eq!(
        after("d-one-2"),
        by_commits[1..]
            .iter()
            .copied()
            .chain(["d-one-1"])
            .collect::<Vec<_>>()
    );
    // The scopes whose term can match each value, and the rows of those scopes in serving order.
    let matching: [(&str, &[&str], &[&str]); 3] = [
        (
            "two",
            &["two", "ranged", "redacted"],
            &[
                "d-two-3",
                "e-two-1",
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
                of_scope(read(true, tip, value, min_rows)),
                expected,
                "{value}"
            );
            assert_eq!(
                of_scope(read(false, tip, value, min_rows)),
                expected,
                "{value}"
            );
        }
    }
    // The 40 rows of `filler` outnumber the rest of the store, so its read walks and serves what the full
    // read serves, the rows with no scope among them.
    let walked = ids(&read(true, tip, "filler", 100));
    assert_eq!(walked, ids(&read(false, tip, "filler", 100)));
    assert_eq!(walked.len(), 46);
    assert!(walked.contains(&"d-none-1".to_string()));

    // The read of one domain's decisions, in object-id order. By the scope's commits it serves the decisions
    // of those commits that are of the domain: no observation, no decision of a commit that no matching
    // decision shares, and not `e-two-1`, which shares a commit and is of another domain.
    let domain_read = |by_commits: bool, requested: i64, domain_id: &str, value: &str| {
        let term = ScopeTermFilter {
            dimension: Dimension::Project,
            value,
        };
        let visible = if by_commits {
            store.visible_domain_decisions_as_of_naming_scope(
                Surface::ExplicitSearch,
                requested,
                domain_id,
                term,
            )
        } else {
            store.visible_domain_decisions_as_of_in_scope(
                Surface::ExplicitSearch,
                requested,
                domain_id,
                Some(term),
            )
        }
        .unwrap();
        ids(&visible.rows)
    };
    let domain = |by_commits: bool, requested: i64, value: &str| {
        domain_read(by_commits, requested, "domain", value)
    };
    assert_eq!(
        domain(false, tip, "one"),
        [
            "d-branch-1",
            "d-either-1",
            "d-none-1",
            "d-none-2",
            "d-one-2",
            "d-one-3",
            "d-ranged-1",
            "d-redacted-1"
        ]
    );
    assert_eq!(
        domain(true, tip, "one"),
        [
            "d-either-1",
            "d-none-2",
            "d-one-2",
            "d-one-3",
            "d-ranged-1",
            "d-redacted-1"
        ]
    );
    assert_eq!(
        domain(true, before_retirement, "one"),
        [
            "d-either-1",
            "d-none-2",
            "d-one-1",
            "d-one-2",
            "d-one-3",
            "d-ranged-1",
            "d-redacted-1"
        ]
    );
    assert_eq!(
        domain(true, tip, "two"),
        [
            "d-ranged-1",
            "d-redacted-1",
            "d-two-1",
            "d-two-2",
            "d-two-3"
        ]
    );
    // The rows of `filler` are more than half the domain's objects, so its read goes through the domain's
    // index and serves what that read serves.
    let walked = domain(true, tip, "filler");
    assert_eq!(walked, domain(false, tip, "filler"));
    assert!(walked.contains(&"d-none-1".to_string()));
    // Six rows name a scope that can match `two`, and the domain `elsewhere` holds two decisions: a domain
    // smaller than the scope is read through its own index, which keeps the decision with no scope.
    assert_eq!(
        domain_read(true, tip, "elsewhere", "two"),
        ["e-none-1", "e-two-1"]
    );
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
