//! Seat h347's check of its prototype (`walk_scopes` in `crates/kernel/src/admission.rs`): on generated stores a
//! matching walk that merges the rows of the scopes it reads answers what the walk by the commit index answers, page
//! by page: the same candidates with the same sizes, the same cut, and the same payloads handed to the test in the same
//! order. The walk by the commit index is the form the default branch takes at `b2a206dc1` wherever two scopes or more
//! name the project; `kernel::set_merge_off` selects it.

#![cfg(feature = "test-support")]

use std::cell::RefCell;

use kernel::applicability::EvalBudget;
use kernel::{
    CommitIntent, DecisionPayload, DecisionSpec, Dimension, DomainSpec, KernelStore,
    MatchingDecisions, ProjectScope, ScopeListSlot, ScopeSpec, ScopeTermFilter, ScopeTermSpec,
    Sensitivity, ServingPosition, WalkBounds,
};

const ALPHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const BETA: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// A generator of the test's own, so a failure names a seed that makes the same store again.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }
}

fn intent(key: String) -> CommitIntent {
    CommitIntent {
        producer: "h347-agrees".to_string(),
        operation_key: key,
        request_digest: "0".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn scope(scope_id: &str, project: &str, entity: Option<&str>) -> ScopeSpec {
    let term = |dimension: &str, value: &str| ScopeTermSpec {
        dimension: dimension.to_string(),
        operator: "exact".to_string(),
        exact_value: Some(value.to_string()),
        ..ScopeTermSpec::default()
    };
    let mut terms = vec![term("project", project)];
    terms.extend(entity.map(|value| term("entity", value)));
    ScopeSpec {
        scope_id: scope_id.to_string(),
        object_id: format!("scope-object-{scope_id}"),
        domain_id: "domain".to_string(),
        source_kind: "fixture".to_string(),
        source_id: format!("scope-{scope_id}"),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
        terms,
    }
}

/// A store of `seed`: the shared scope of `ALPHA`, a second one and one for each of three principals where the seed has
/// them, one of `BETA`, and commits of one to five decisions under these scopes and under none, some of which retire
/// an earlier decision. Returns the commits that hold decisions.
fn store(root: &std::path::Path, seed: u64) -> (KernelStore, Vec<i64>) {
    let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let store = KernelStore::open(root).unwrap();
    let mut scopes: Vec<Option<String>> = vec![None, Some("w".to_string()), Some("x".to_string())];
    store
        .commit(intent("scopes".to_string()), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain".to_string(),
                object_id: "domain-object".to_string(),
                name: "fixture".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            envelope.insert_scope(scope("w", ALPHA, None))?;
            envelope.insert_scope(scope("x", BETA, None))?;
            if rng.below(2) == 0 {
                envelope.insert_scope(scope("w2", ALPHA, None))?;
                scopes.push(Some("w2".to_string()));
            }
            for principal in 0..3 {
                if rng.below(3) > 0 {
                    let id = format!("p{principal}");
                    envelope.insert_scope(scope(&id, ALPHA, Some(&format!("principal:{id}"))))?;
                    scopes.push(Some(id));
                }
            }
            Ok(String::new())
        })
        .unwrap();
    let mut live: Vec<String> = Vec::new();
    let mut commits = Vec::new();
    for commit in 0..3 + rng.below(30) {
        let rows = 1 + rng.below(5);
        let retired = (!live.is_empty() && rng.below(3) == 0)
            .then(|| live.swap_remove(rng.below(live.len())));
        let specs: Vec<DecisionSpec> = (0..rows)
            .map(|row| {
                // The ids of a commit sort against the order written in every second commit.
                let place = if commit % 2 == 0 { row } else { rows - 1 - row };
                let object = format!("o-{commit:03}-{place}");
                let held = scopes[rng.below(scopes.len())].clone();
                let needle = if rng.below(3) > 0 { "needle" } else { "thread" };
                let filler = "x".repeat(rng.below(90));
                live.push(object.clone());
                DecisionSpec {
                    decision_id: format!("d-{commit:03}-{row}"),
                    object_id: object.clone(),
                    domain_id: "domain".to_string(),
                    proposition_id: None,
                    scope_id: held.clone(),
                    anchor_id: None,
                    evidence_id: None,
                    decision_kind: "architecture".to_string(),
                    payload: DecisionPayload {
                        summary: format!("a line with the {needle} in it {filler}"),
                        rationale: format!("under {held:?} {object}"),
                    },
                    source_kind: "fixture".to_string(),
                    source_id: object,
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                }
            })
            .collect();
        store
            .commit(intent(format!("rows-{commit}")), |envelope| {
                for spec in specs {
                    envelope.insert_decision(spec)?;
                }
                if let Some(object) = &retired {
                    envelope.retire_decision(object)?;
                }
                Ok(String::new())
            })
            .unwrap();
        commits.push(store.tip().unwrap());
    }
    (store, commits)
}

/// One walk under `ALPHA`'s term, in the form `merge_off` selects, with the payloads its test was handed.
fn walk(
    store: &KernelStore,
    reader: &ProjectScope,
    as_of: i64,
    after: Option<(i64, &str)>,
    bounds: WalkBounds,
    merge_off: bool,
) -> Result<(MatchingDecisions, Vec<String>), kernel::KernelError> {
    let handed = RefCell::new(Vec::new());
    let mut keeps = |_: &str, payload: &[u8]| {
        let text = String::from_utf8(payload.to_vec()).unwrap();
        let needle = text.contains("needle");
        handed.borrow_mut().push(text);
        needle
    };
    kernel::set_merge_off(merge_off);
    let found = store.matching_decisions_within_budget(
        as_of,
        after.map(|(created_commit_seq, object_id)| ServingPosition {
            created_commit_seq,
            object_id,
        }),
        ScopeTermFilter {
            dimension: Dimension::Project,
            value: ALPHA,
        },
        reader,
        None,
        &ScopeListSlot::default(),
        bounds,
        &mut keeps,
        &EvalBudget::unbounded(),
    );
    kernel::set_merge_off(false);
    found.map(|found| (found, handed.into_inner()))
}

const UNBOUNDED: WalkBounds = WalkBounds {
    decisions: usize::MAX,
    payload_bytes: u64::MAX,
    largest_payload: u64::MAX,
};

#[test]
fn a_merged_walk_answers_what_the_walk_by_commits_answers_on_generated_stores() {
    let seeds: u64 = std::env::var("H347_SEEDS")
        .ok()
        .and_then(|seeds| seeds.parse().ok())
        .unwrap_or(120);
    let everyone = ProjectScope::new(ALPHA).unwrap();
    // Walks compared, and of them those that the prototype merged where the default branch reads the commit index.
    let (mut walks, mut merged, mut candidates) = (0usize, 0usize, 0usize);
    for seed in 1..=seeds {
        let root = tempfile::tempdir().unwrap();
        let (store, commits) = store(root.path(), seed);
        let tip = store.tip().unwrap();
        let middle = commits[commits.len() / 2];
        let mut rng = Rng(seed | 1);
        let readers: Vec<ProjectScope> = std::iter::once(everyone.clone())
            .chain(
                ["p0", "p1", "p2", "p9"]
                    .iter()
                    .map(|name| everyone.clone().with_entity(&format!("principal:{name}"))),
            )
            .collect();
        let bounds = [
            UNBOUNDED,
            WalkBounds {
                decisions: 1,
                ..UNBOUNDED
            },
            WalkBounds {
                decisions: 2,
                ..UNBOUNDED
            },
            WalkBounds {
                decisions: 5,
                ..UNBOUNDED
            },
            WalkBounds {
                payload_bytes: 200,
                ..UNBOUNDED
            },
            WalkBounds {
                largest_payload: 90,
                ..UNBOUNDED
            },
        ];
        for (reader_at, reader) in readers.iter().enumerate() {
            for as_of in [tip, middle] {
                for bound in bounds {
                    // From the newest row, and from a position inside a commit.
                    let inside = (
                        commits[rng.below(commits.len())],
                        format!("o-{:03}-1", rng.below(33)),
                    );
                    for start in [None, Some(inside)] {
                        let mut after = start;
                        for _page in 0..400 {
                            let position =
                                after.as_ref().map(|(commit, id)| (*commit, id.as_str()));
                            let by_commits = walk(&store, reader, as_of, position, bound, true);
                            let by_scopes = walk(&store, reader, as_of, position, bound, false);
                            let context = format!(
                                "seed {seed} reader {reader_at} as_of {as_of} bound {bound:?} after {after:?}"
                            );
                            let (Ok(by_commits), Ok(by_scopes)) = (&by_commits, &by_scopes) else {
                                panic!("a walk failed: {context}: {by_commits:?} {by_scopes:?}");
                            };
                            assert!(
                                !by_commits.0.by_scope
                                    || !by_scopes.0.by_scope
                                    || by_commits == by_scopes
                            );
                            assert_eq!(
                                by_scopes.0.candidates, by_commits.0.candidates,
                                "{context}"
                            );
                            assert_eq!(by_scopes.0.cut, by_commits.0.cut, "{context}");
                            assert_eq!(by_scopes.0.tip, by_commits.0.tip, "{context}");
                            assert_eq!(by_scopes.1, by_commits.1, "the payloads tested: {context}");
                            walks += 1;
                            merged += usize::from(by_scopes.0.by_scope && !by_commits.0.by_scope);
                            candidates += by_scopes.0.candidates.len();
                            match by_scopes.0.cut {
                                Some(cut) => after = Some((cut, String::new())),
                                None => break,
                            }
                        }
                    }
                }
            }
        }
    }
    println!("H347 agrees: seeds={seeds} walks={walks} merged={merged} candidates={candidates}");
    // The stores hold what the check is for: walks that the prototype merges, with candidates in them.
    assert!(merged * 5 > walks, "{merged} of {walks} walks were merged");
    assert!(candidates > walks);
}

/// A row that stands out of the order of the commits sends a merged walk through the commit index, as it sends the walk
/// of one scope: in each generated store one decision of a scope that names the project is moved back to the oldest
/// commit, by a statement of the test's own, and a walk from the newest row lists in either form what the walk by
/// commits lists. Rejects a merged walk that trusts the order of the rows, which would list the moved decision under
/// its newer neighbours' commit or pass it. A walk that goes on behind a position is not held to this: the kernel
/// says of the walk of one scope that a decision out of the order which neither of its checks meets can be left out.
#[test]
fn a_row_out_of_order_sends_a_merged_walk_through_the_commit_index() {
    let everyone = ProjectScope::new(ALPHA).unwrap();
    let (mut moved_stores, mut gave_way) = (0usize, 0usize);
    for seed in 1..=60u64 {
        let root = tempfile::tempdir().unwrap();
        let (store, commits) = store(root.path(), seed);
        let tip = store.tip().unwrap();
        let older = commits[0];
        // The third newest decision of the scopes of the project, where a newer commit than the oldest created it.
        let connection = rusqlite::Connection::open(root.path().join("kernel.sqlite")).unwrap();
        let moved: Option<String> = connection
            .query_row(
                "SELECT object_id FROM decisions
                 WHERE scope_id IN ('w','w2','p0','p1','p2') AND created_commit_seq>?1
                   AND invalidated_commit_seq IS NULL
                 ORDER BY rowid DESC LIMIT 1 OFFSET 2",
                [older],
                |row| row.get(0),
            )
            .ok();
        let Some(moved) = moved else { continue };
        let changed = connection
            .execute(
                "UPDATE decisions SET created_commit_seq=?1 WHERE object_id=?2",
                rusqlite::params![older, moved],
            )
            .unwrap();
        assert_eq!(changed, 1);
        moved_stores += 1;
        for name in ["p0", "p1", "p2"] {
            let reader = everyone.clone().with_entity(&format!("principal:{name}"));
            let by_commits = walk(&store, &reader, tip, None, UNBOUNDED, true).unwrap();
            let by_scopes = walk(&store, &reader, tip, None, UNBOUNDED, false).unwrap();
            let context = format!("seed {seed} reader {name}");
            assert_eq!(by_scopes.0.candidates, by_commits.0.candidates, "{context}");
            assert_eq!(by_scopes.0.cut, by_commits.0.cut, "{context}");
            gave_way += usize::from(!by_scopes.0.by_scope);
        }
    }
    println!("H347 out of order: stores={moved_stores} walks_that_gave_way={gave_way}");
    assert!(moved_stores > 30 && gave_way > moved_stores);
}
