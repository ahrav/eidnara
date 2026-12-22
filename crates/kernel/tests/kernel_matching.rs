//! The walk of a matching page read: `KernelStore::matching_decisions_within_budget`. Each test holds the walk to
//! a list worked from the rows the test wrote: which decisions hold the needle, under which scope, and in which
//! commit.

#![cfg(feature = "test-support")]

use std::cell::RefCell;

use kernel::applicability::EvalBudget;
use kernel::{
    CommitIntent, DecisionPayload, DecisionSpec, Dimension, DomainSpec, KernelStore,
    MatchingDecisions, ScopeSpec, ScopeTermFilter, ScopeTermSpec, Sensitivity, ServingPosition,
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

/// The object id of the decision `row` of commit `commit`. The ids of one commit sort in neither the order they are
/// written in nor its reverse, nor in the order of their decision ids, so a walk that kept the order it read a
/// commit's rows in, by either index, would list them wrong.
fn object_id(commit: usize, row: usize) -> String {
    format!("object-{commit:02}-{}", (row * 3) % COMMIT_ROWS)
}

/// One decision a store was written with: its creating commit sequence, its id, its scope and whether it holds the
/// needle.
struct Row {
    created: i64,
    object_id: String,
    scope: Option<&'static str>,
    needle: bool,
}

/// A store of [`COMMITS`] commits behind its domain and scopes, and each decision it holds, in the order written.
/// Each payload's rationale names the decision's scope, so a test sees whose payload a walk tested.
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
                    let scope = scope_of(commit, row, second);
                    let summary = if holds_needle(commit, row) {
                        "a line with the needle in it"
                    } else {
                        "a line without it"
                    };
                    envelope.insert_decision(DecisionSpec {
                        decision_id: format!("decision-{commit:02}-{row}"),
                        object_id: object.clone(),
                        domain_id: "domain".to_string(),
                        proposition_id: None,
                        scope_id: scope.map(str::to_string),
                        anchor_id: None,
                        evidence_id: None,
                        decision_kind: "architecture".to_string(),
                        payload: DecisionPayload {
                            summary: summary.to_string(),
                            rationale: format!("under {}", scope.unwrap_or("no scope")),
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

/// The decisions of `written` created at or before `as_of` that hold the needle under a scope of `alpha`, in
/// serving order: the newer commit first, then the lower id.
fn expected(written: &[Row], as_of: i64) -> Vec<(i64, String)> {
    let mut rows: Vec<(i64, String)> = written
        .iter()
        .filter(|row| row.created <= as_of && row.needle && of_alpha(row.scope))
        .map(|row| (row.created, row.object_id.clone()))
        .collect();
    rows.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| left.1.cmp(&right.1)));
    rows
}

const ALPHA: ScopeTermFilter<'static> = ScopeTermFilter {
    dimension: Dimension::Project,
    value: "alpha",
};

fn of_alpha(scope: Option<&str>) -> bool {
    matches!(scope, Some("scope-a" | "scope-a2"))
}

/// One walk of `store` under `alpha`'s term at `as_of` behind `after`, testing at most `most` decisions, with the
/// payloads its test was handed.
fn walk(
    store: &KernelStore,
    as_of: i64,
    after: Option<(i64, &str)>,
    own_scope: Option<&str>,
    most: usize,
) -> Result<(MatchingDecisions, Vec<String>), kernel::KernelError> {
    let handed = RefCell::new(Vec::new());
    let mut keeps = |payload: &[u8]| {
        let text = String::from_utf8(payload.to_vec()).unwrap();
        let needle = text.contains("needle");
        handed.borrow_mut().push(text);
        needle
    };
    let found = store.matching_decisions_within_budget(
        as_of,
        after.map(|(created_commit_seq, object_id)| ServingPosition {
            created_commit_seq,
            object_id,
        }),
        ALPHA,
        own_scope,
        most,
        &mut keeps,
        &EvalBudget::unbounded(),
    )?;
    Ok((found, handed.into_inner()))
}

/// The written decisions the walk tests at `as_of`: those of `alpha`'s scopes.
fn tested_at(written: &[Row], as_of: i64) -> usize {
    written
        .iter()
        .filter(|row| row.created <= as_of && of_alpha(row.scope))
        .count()
}

/// Under a term one scope can match, the walk reads that scope's rows alone and hands its test no payload of
/// another scope; under a term two scopes can match, it reads by commits and tests the decisions of those two
/// scopes alone. Either way it lists the decisions that hold the needle in serving order, each commit's sorted by
/// id against the order written, and a snapshot older than the tip leaves the later commits out.
#[test]
fn the_candidates_are_the_matching_scopes_decisions_that_hold_the_needle_in_serving_order() {
    for second in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), second);
        let tip = store.tip().unwrap();
        let middle = written[5 * COMMIT_ROWS].created;
        for as_of in [tip, middle] {
            let (found, handed) = walk(&store, as_of, None, None, usize::MAX).unwrap();
            assert_eq!(found.by_scope, !second, "one scope is read by its own rows");
            assert_eq!(found.cut, None);
            assert_eq!(found.candidates, expected(&written, as_of));
            assert_eq!(found.tested, tested_at(&written, as_of));
            assert_eq!(handed.len(), found.tested);
            assert!(
                handed
                    .iter()
                    .all(|payload| payload.contains("under scope-a")),
                "a payload of another scope was tested: {handed:?}"
            );
            let scopes: &[&str] = if second {
                &["scope-a", "scope-a2"]
            } else {
                &["scope-a"]
            };
            assert_eq!(found.scopes, scopes);
        }
    }
}

/// Walks that go on behind each cut list every candidate once, in order. Each walk tests whole commits, at most
/// its bound of decisions unless its first commit alone holds more, and ends before the commit that would pass the
/// bound, which it names; the last walk tests the oldest commit.
#[test]
fn walks_that_go_on_behind_each_cut_list_each_candidate_once() {
    for second in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), second);
        let tip = store.tip().unwrap();
        let all = expected(&written, tip);
        let per_commit = |created: i64| {
            written
                .iter()
                .filter(|row| row.created == created && of_alpha(row.scope))
                .count()
        };
        for most in [0, 1, 4, 5, 9, 10, 100] {
            let mut listed: Vec<(i64, String)> = Vec::new();
            let mut after: Option<i64> = None;
            let mut walks = 0;
            loop {
                let (found, _) = walk(&store, tip, after.map(|cut| (cut, "")), None, most).unwrap();
                walks += 1;
                assert_eq!(found.by_scope, !second);
                let newest = after.unwrap_or(tip);
                let commits: Vec<i64> = written
                    .iter()
                    .map(|row| row.created)
                    .filter(|&created| {
                        created <= newest && found.cut.is_none_or(|cut| created > cut)
                    })
                    .collect::<std::collections::BTreeSet<_>>()
                    .into_iter()
                    .collect();
                let whole: usize = commits.iter().map(|&created| per_commit(created)).sum();
                assert_eq!(
                    found.tested, whole,
                    "a walk tests its commits whole ({most})"
                );
                let first = commits.last().map_or(0, |&created| per_commit(created));
                assert!(
                    found.tested <= most.max(first),
                    "{} tested past the bound {most}",
                    found.tested
                );
                if let Some(cut) = found.cut {
                    assert!(
                        found.tested + per_commit(cut) > most,
                        "the cut commit fits the bound ({most})"
                    );
                }
                listed.extend(found.candidates);
                match found.cut {
                    Some(cut) => after = Some(cut),
                    None => break,
                }
            }
            assert_eq!(listed, all, "{most}");
            if most < 10 {
                assert!(walks > 1, "a bound of {most} cuts the walk");
            }
        }
    }
}

/// A walk that starts inside a commit lists the candidates of that commit behind the position alone, and never the
/// position's own row.
#[test]
fn a_walk_behind_a_position_inside_a_commit_lists_the_rest_of_the_commit() {
    for second in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), second);
        let tip = store.tip().unwrap();
        let all = expected(&written, tip);
        for (position, (created, object_id)) in all.iter().enumerate() {
            let (found, _) =
                walk(&store, tip, Some((*created, object_id)), None, usize::MAX).unwrap();
            assert_eq!(found.candidates, all[position + 1..], "behind {object_id}");
        }
    }
}

/// The walk checks the own scope it is passed, as a page's first chunk does: a scope whose stored term does not
/// decode fails the walk, where a walk passed no own scope, or one the store does not hold, lists the scope's
/// candidates.
#[test]
fn a_walk_checks_the_own_scope_it_is_passed() {
    let root = tempfile::tempdir().unwrap();
    let (store, written) = store(root.path(), false);
    let tip = store.tip().unwrap();
    let listed = |own_scope: Option<&str>| {
        walk(&store, tip, None, own_scope, usize::MAX).map(|(found, _)| found.candidates)
    };
    let all = expected(&written, tip);
    assert_eq!(listed(Some("scope-a")).unwrap(), all);
    let changed = connection(root.path())
        .execute(
            "UPDATE scope_term SET exact_value=NULL,set_values=CAST('not json' AS BLOB)
             WHERE scope_id='scope-a' AND dimension='branch'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);
    assert!(matches!(
        listed(Some("scope-a")),
        Err(kernel::KernelError::CorruptCanonicalRow)
    ));
    assert_eq!(listed(None).unwrap(), all);
    assert_eq!(listed(Some("absent")).unwrap(), all);
}

fn connection(root: &std::path::Path) -> rusqlite::Connection {
    rusqlite::Connection::open(root.join("kernel.sqlite")).unwrap()
}

/// The order a walk of one scope rests on holds in the stores the kernel writes: the table's rows stand in the
/// order of their commits.
#[test]
fn the_kernel_writes_decisions_in_the_order_of_their_commits() {
    for second in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (_store, written) = store(root.path(), second);
        let stored: Vec<i64> = connection(root.path())
            .prepare("SELECT created_commit_seq FROM decisions ORDER BY rowid")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(
            stored,
            written.iter().map(|row| row.created).collect::<Vec<_>>()
        );
    }
}

/// A row the walk of one scope meets out of the order of the commits sends it through the commit index, which
/// lists every candidate still: a decision of scope `scope-a` moved back to the third commit from the middle of
/// the scope's rows, read at the tip and at a snapshot behind its commit, and from the scope's newest row, read at
/// a snapshot older than the commit it was written in.
#[test]
fn a_row_out_of_commit_order_sends_the_walk_through_the_commit_index() {
    let middle = (6, 3);
    let newest = (COMMITS - 1, COMMIT_ROWS - 1);
    for ((commit, row), at) in [(middle, None), (middle, Some(8)), (newest, Some(5))] {
        let root = tempfile::tempdir().unwrap();
        let (store, mut written) = store(root.path(), false);
        let older = written[2 * COMMIT_ROWS].created;
        let moved = &mut written[commit * COMMIT_ROWS + row];
        assert!(moved.scope == Some("scope-a") && moved.needle);
        moved.created = older;
        let moved_id = moved.object_id.clone();
        let changed = connection(root.path())
            .execute(
                "UPDATE decisions SET created_commit_seq=?1 WHERE object_id=?2",
                rusqlite::params![older, moved_id],
            )
            .unwrap();
        assert_eq!(changed, 1);
        let as_of = at.map_or(store.tip().unwrap(), |at| written[at * COMMIT_ROWS].created);
        let (found, _) = walk(&store, as_of, None, None, usize::MAX).unwrap();
        assert!(!found.by_scope, "{commit}/{row} at {as_of}");
        assert_eq!(found.candidates, expected(&written, as_of));
        assert!(found.candidates.contains(&(older, moved_id)));
    }
}
