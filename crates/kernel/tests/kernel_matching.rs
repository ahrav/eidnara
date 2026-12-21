//! Prototype of an outside seat (h47): the candidates of a matching page read. Each test holds
//! `KernelStore::matching_decisions_within_budget` to a list worked from the rows the test wrote: which decisions
//! hold the needle, under which scope, and in which commit.

#![cfg(feature = "test-support")]

use kernel::applicability::EvalBudget;
use kernel::{
    CommitIntent, DecisionPayload, DecisionSpec, Dimension, DomainSpec, KernelStore, ScopeSpec,
    ScopeTermFilter, ScopeTermSpec, Sensitivity, ServingPosition,
};

/// Commits of the store, each of [`COMMIT_ROWS`] decisions.
const COMMITS: usize = 12;
const COMMIT_ROWS: usize = 7;

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "kernel-matching-test".to_string(),
        operation_key: key.to_string(),
        request_digest: "0".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn project_scope(scope_id: &str, project: &str) -> ScopeSpec {
    ScopeSpec {
        scope_id: scope_id.to_string(),
        object_id: format!("scope-object-{scope_id}"),
        domain_id: "domain".to_string(),
        source_kind: "fixture".to_string(),
        source_id: format!("scope-{scope_id}"),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
        terms: vec![
            ScopeTermSpec {
                dimension: "branch".to_string(),
                operator: "exact".to_string(),
                exact_value: Some("main".to_string()),
                ..ScopeTermSpec::default()
            },
            ScopeTermSpec {
                dimension: "project".to_string(),
                operator: "exact".to_string(),
                exact_value: Some(project.to_string()),
                ..ScopeTermSpec::default()
            },
        ],
    }
}

/// The scope of the decision `row` of commit `commit`: two scopes of the project `alpha`, where `second` says the
/// store holds its second one, one of `beta`, and none for every seventh row.
fn scope_of(commit: usize, row: usize, second: bool) -> Option<&'static str> {
    match (commit + row) % 7 {
        0 => None,
        1..=3 => Some("scope-a"),
        4 if second => Some("scope-a2"),
        4 => Some("scope-a"),
        _ => Some("scope-b"),
    }
}

/// Whether the decision `row` of commit `commit` holds the needle: two rows in three, the same in every scope.
fn holds_needle(commit: usize, row: usize) -> bool {
    (commit * 3 + row) % 3 != 2
}

/// The object id of the decision `row` of commit `commit`. The ids of one commit sort against the order they are
/// written in, so a walk that kept the written order would list them wrong.
fn object_id(commit: usize, row: usize) -> String {
    format!("object-{commit:02}-{}", COMMIT_ROWS - row)
}

/// A store of [`COMMITS`] commits behind its domain and scopes, and each decision's creating commit sequence, id,
/// scope and whether it holds the needle, in the order written.
fn store(root: &std::path::Path, second: bool) -> (KernelStore, Vec<Row>) {
    let store = KernelStore::open(root).unwrap();
    store
        .commit(intent("domain"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain".to_string(),
                object_id: "domain-object".to_string(),
                name: "fixture".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            envelope.insert_scope(project_scope("scope-a", "alpha"))?;
            if second {
                envelope.insert_scope(project_scope("scope-a2", "alpha"))?;
            }
            envelope.insert_scope(project_scope("scope-b", "beta"))?;
            Ok(String::new())
        })
        .unwrap();
    let mut written = Vec::new();
    for commit in 0..COMMITS {
        store
            .commit(intent(&format!("rows-{commit}")), |envelope| {
                for row in 0..COMMIT_ROWS {
                    let object = object_id(commit, row);
                    let text = if holds_needle(commit, row) {
                        "a line with the needle in it"
                    } else {
                        "a line without it"
                    };
                    envelope.insert_decision(DecisionSpec {
                        decision_id: format!("decision-{object}"),
                        object_id: object.clone(),
                        domain_id: "domain".to_string(),
                        proposition_id: None,
                        scope_id: scope_of(commit, row, second).map(str::to_string),
                        anchor_id: None,
                        evidence_id: None,
                        decision_kind: "architecture".to_string(),
                        payload: DecisionPayload {
                            summary: text.to_string(),
                            rationale: String::new(),
                        },
                        source_kind: "fixture".to_string(),
                        source_id: object,
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                    })?;
                }
                Ok(String::new())
            })
            .unwrap();
        let created = store.tip().unwrap();
        for row in 0..COMMIT_ROWS {
            written.push(Row {
                created,
                object_id: object_id(commit, row),
                scope: scope_of(commit, row, second),
                needle: holds_needle(commit, row),
            });
        }
    }
    (store, written)
}

/// One decision a store was written with: its creating commit sequence, its id, its scope and whether it holds the
/// needle.
struct Row {
    created: i64,
    object_id: String,
    scope: Option<&'static str>,
    needle: bool,
}

type Written = [Row];

/// The decisions of `written` created at or before `as_of` that hold the needle under a scope `kept` admits, in
/// serving order: the newer commit first, then the lower id.
fn expected(
    written: &Written,
    as_of: i64,
    kept: impl Fn(Option<&str>) -> bool,
) -> Vec<(i64, String)> {
    let mut rows: Vec<(i64, String)> = written
        .iter()
        .filter(|row| row.created <= as_of && row.needle && kept(row.scope))
        .map(|row| (row.created, row.object_id.clone()))
        .collect();
    rows.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| left.1.cmp(&right.1)));
    rows
}

fn needle(payload: &[u8]) -> bool {
    payload.windows(6).any(|window| window == b"needle")
}

const ALPHA: ScopeTermFilter<'static> = ScopeTermFilter {
    dimension: Dimension::Project,
    value: "alpha",
};

fn of_alpha(scope: Option<&str>) -> bool {
    matches!(scope, Some("scope-a" | "scope-a2"))
}

/// Under a term one scope can match, the walk reads that scope's rows alone and lists its decisions that hold the
/// needle, in serving order; with no term, and under a term two scopes can match, it reads by commits and lists
/// the same decisions of the scopes the term can match. A snapshot older than the tip leaves the later commits out.
#[test]
fn the_candidates_are_the_scopes_decisions_that_hold_the_needle_in_serving_order() {
    let budget = EvalBudget::unbounded();
    let mut keeps = needle;
    for second in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), second);
        let tip = store.tip().unwrap();
        let middle = written[5 * COMMIT_ROWS].created;
        for as_of in [tip, middle] {
            let found = store
                .matching_decisions_within_budget(
                    as_of,
                    None,
                    usize::MAX,
                    Some(ALPHA),
                    None,
                    &mut keeps,
                    &budget,
                )
                .unwrap();
            assert_eq!(found.by_scope, !second, "one scope is read by its own rows");
            assert!(found.exhausted);
            assert_eq!(found.ids, expected(&written, as_of, of_alpha));
            let tested = written
                .iter()
                .filter(|row| row.created <= as_of && of_alpha(row.scope))
                .count();
            assert_eq!(
                found.scanned, tested as u64,
                "no payload of another scope is tested"
            );

            let every = store
                .matching_decisions_within_budget(
                    as_of,
                    None,
                    usize::MAX,
                    None,
                    None,
                    &mut keeps,
                    &budget,
                )
                .unwrap();
            assert!(!every.by_scope && every.exhausted);
            assert_eq!(every.ids, expected(&written, as_of, |_| true));
        }
    }
}

/// Walks that end behind a commit and go on behind their last candidate list every candidate once, in order: each
/// walk but the last holds more than `most` candidates and ends with a commit whole, and the last is exhausted.
#[test]
fn walks_that_go_on_behind_their_last_candidate_list_each_candidate_once() {
    let budget = EvalBudget::unbounded();
    let mut keeps = needle;
    for second in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), second);
        let tip = store.tip().unwrap();
        let all = expected(&written, tip, of_alpha);
        for most in [0, 1, 2, 5, 100] {
            let mut listed: Vec<(i64, String)> = Vec::new();
            loop {
                let last = listed.last().cloned();
                let after = last.as_ref().map(|(created, object_id)| ServingPosition {
                    created_commit_seq: *created,
                    object_id,
                });
                let found = store
                    .matching_decisions_within_budget(
                        tip,
                        after,
                        most,
                        Some(ALPHA),
                        None,
                        &mut keeps,
                        &budget,
                    )
                    .unwrap();
                assert_eq!(found.by_scope, !second);
                let exhausted = found.exhausted;
                if !exhausted {
                    assert!(found.ids.len() > most, "{most}");
                }
                listed.extend(found.ids);
                if exhausted {
                    break;
                }
                let (ended_at, _) = listed.last().unwrap();
                let held = listed
                    .iter()
                    .filter(|(created, _)| created == ended_at)
                    .count();
                let whole = all
                    .iter()
                    .filter(|(created, _)| created == ended_at)
                    .count();
                assert_eq!(
                    held, whole,
                    "a walk ends with its last commit whole ({most})"
                );
            }
            assert_eq!(listed, all, "{most}");
        }
    }
}

/// A walk that starts inside a commit lists the candidates of that commit behind the position alone.
#[test]
fn a_walk_behind_a_position_inside_a_commit_lists_the_rest_of_the_commit() {
    let budget = EvalBudget::unbounded();
    let mut keeps = needle;
    for second in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), second);
        let tip = store.tip().unwrap();
        let all = expected(&written, tip, of_alpha);
        for (position, (created, object_id)) in all.iter().enumerate() {
            let after = ServingPosition {
                created_commit_seq: *created,
                object_id,
            };
            let found = store
                .matching_decisions_within_budget(
                    tip,
                    Some(after),
                    usize::MAX,
                    Some(ALPHA),
                    None,
                    &mut keeps,
                    &budget,
                )
                .unwrap();
            assert_eq!(found.ids, all[position + 1..], "behind {object_id}");
        }
    }
}

/// The walk checks the own scope it is passed, as a page's first chunk does: under its project's term a scope
/// whose stored term does not decode fails the walk, where a walk passed no own scope, or one the store does not
/// hold, lists the scope's candidates.
#[test]
fn a_walk_checks_the_own_scope_it_is_passed() {
    let budget = EvalBudget::unbounded();
    let mut keeps = needle;
    let root = tempfile::tempdir().unwrap();
    let (store, written) = store(root.path(), false);
    let tip = store.tip().unwrap();
    let mut walk = |own_scope: Option<&str>| {
        store
            .matching_decisions_within_budget(
                tip,
                None,
                usize::MAX,
                Some(ALPHA),
                own_scope,
                &mut keeps,
                &budget,
            )
            .map(|found| found.ids)
    };
    let all = expected(&written, tip, of_alpha);
    assert_eq!(walk(Some("scope-a")).unwrap(), all);
    let changed = rusqlite::Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE scope_term SET exact_value=NULL,set_values=CAST('not json' AS BLOB)
             WHERE scope_id='scope-a' AND dimension='branch'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);
    assert!(matches!(
        walk(Some("scope-a")),
        Err(kernel::KernelError::CorruptCanonicalRow)
    ));
    assert_eq!(walk(None).unwrap(), all);
    assert_eq!(walk(Some("absent")).unwrap(), all);
}
