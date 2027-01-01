//! The merged walk of a matching page read, held to the walk by the commit index and to a list worked from the rows
//! that each store was written with.
//!
//! `KernelStore::matching_decisions_within_budget` reads one admitted scope through the scope index and, at the
//! default branch's tip, two or more through the commit index, where it steps over every decision of the store. The
//! prototype of the outside seat h541 reads two or more admitted scopes through the scope index as one list
//! (`kernel::set_merged_matching_walk`). Each store here is generated from a seed: commits of decisions under a shared
//! scope, under the scopes of two principals, under another project's scope and under none, in ids that sort against
//! the order written, some of them retired later. Every walk is made in both forms, at several snapshots, positions
//! and bounds, and the two answers are held equal in every member but the form. A walk with no bound is also held to
//! the list that the rows give, and the pages of a bounded walk, laid one behind the other, to that same list.
//!
//! The tests of this file switch a setting of the process, so they stand in a file of their own and take turns.

#![cfg(feature = "test-support")]

use std::cell::RefCell;
use std::sync::{Mutex, PoisonError};

use kernel::applicability::EvalBudget;
use kernel::{
    CommitIntent, DecisionPayload, DecisionSpec, Dimension, DomainSpec, KernelError, KernelStore,
    MatchingDecisions, ProjectScope, ScopeListSlot, ScopeSpec, ScopeTermFilter, ScopeTermSpec,
    Sensitivity, ServingPosition, WalkBounds, set_merged_matching_walk,
};

const ALPHA_DIGEST: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const BETA_DIGEST: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

const ALPHA: ScopeTermFilter<'static> = ScopeTermFilter {
    dimension: Dimension::Project,
    value: ALPHA_DIGEST,
};

/// The scopes a decision can stand under: the project's shared one, those of two principals, another project's.
const SHARED: &str = "scope-shared";
const HERS: &str = "scope-hers";
const HIS: &str = "scope-his";
const BETA: &str = "scope-beta";

/// A generator of the numbers a store is laid out by: the 64-bit linear congruential one of Knuth's MMIX.
struct Draws(u64);

impl Draws {
    fn next(&mut self) -> u64 {
        self.0 = (self.0)
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    /// A number below `bound`.
    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }
}

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "kernel-matching-merged-test".to_string(),
        operation_key: key.to_string(),
        request_digest: "0".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

/// The scope `scope_id` of the project `project`, which `principal` alone reads where one is named.
fn scope(scope_id: &str, project: &str, principal: Option<&str>) -> ScopeSpec {
    let term = |dimension: &str, value: String| ScopeTermSpec {
        dimension: dimension.to_string(),
        operator: "exact".to_string(),
        exact_value: Some(value),
        ..ScopeTermSpec::default()
    };
    let mut terms = vec![term("project", project.to_string())];
    terms.extend(principal.map(|name| term("entity", format!("principal:{name}"))));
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

/// One decision a store was written with.
#[derive(Debug, Clone)]
struct Row {
    created: i64,
    /// The commit that retired it, where one did.
    retired: Option<i64>,
    object_id: String,
    scope: Option<&'static str>,
    needle: bool,
}

/// A store laid out by `seed`, and each decision it holds, in the order written. A commit holds one to six
/// decisions, each under one of the four scopes or under none; two in three hold the needle. Behind the commits,
/// up to three commits each retire one decision. Commits of the other project's alone stand between them.
fn store(root: &std::path::Path, seed: u64) -> (KernelStore, Vec<Row>) {
    let mut draws = Draws(seed);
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
            envelope.insert_scope(scope(SHARED, ALPHA_DIGEST, None))?;
            envelope.insert_scope(scope(HERS, ALPHA_DIGEST, Some("hers")))?;
            envelope.insert_scope(scope(HIS, ALPHA_DIGEST, Some("his")))?;
            envelope.insert_scope(scope(BETA, BETA_DIGEST, None))?;
            Ok(String::new())
        })
        .unwrap();
    let mut written: Vec<Row> = Vec::new();
    let commits = 2 + draws.below(11);
    for commit in 0..commits {
        // Which scopes the commits favour differs by store, so some stores hold no row of one scope.
        let favoured = draws.below(5);
        let rows: Vec<Row> = (0..1 + draws.below(6))
            .map(|row| {
                let scope = match (draws.below(8), favoured) {
                    (0, _) => None,
                    (1 | 2, _) | (5, 0) | (6, 0) => Some(SHARED),
                    (3, _) | (5, 1) | (6, 1) => Some(HERS),
                    (4, _) | (5, 2) => Some(HIS),
                    _ => Some(BETA),
                };
                Row {
                    created: 0,
                    retired: None,
                    // The ids of a commit sort against the order they are written in.
                    object_id: format!("object-{:03}-{commit:02}-{row}", draws.below(1000)),
                    scope,
                    needle: draws.below(3) != 0,
                }
            })
            .collect();
        store
            .commit(intent(&format!("rows-{commit}")), |envelope| {
                for row in &rows {
                    insert(envelope, &row.object_id, row.scope, row.needle)?;
                }
                Ok(String::new())
            })
            .unwrap();
        let created = store.tip().unwrap();
        written.extend(rows.into_iter().map(|row| Row { created, ..row }));
        if draws.below(3) == 0 {
            let object = format!("beta-alone-{commit:02}");
            let alone = store.commit(intent(&object), |envelope| {
                insert(envelope, &object, Some(BETA), true)?;
                Ok(String::new())
            });
            alone.unwrap();
        }
    }
    for retirement in 0..draws.below(4) {
        let position = draws.below(written.len() as u64) as usize;
        if written[position].retired.is_some() {
            continue;
        }
        let object_id = written[position].object_id.clone();
        store
            .commit(intent(&format!("retire-{retirement}")), |envelope| {
                envelope.retire_decision(&object_id)?;
                Ok(String::new())
            })
            .unwrap();
        written[position].retired = Some(store.tip().unwrap());
    }
    (store, written)
}

fn insert(
    envelope: &mut kernel::Envelope<'_>,
    object_id: &str,
    scope: Option<&str>,
    needle: bool,
) -> Result<(), KernelError> {
    let summary = if needle {
        "a line with the needle in it"
    } else {
        "a line without it"
    };
    envelope.insert_decision(DecisionSpec {
        decision_id: format!("decision-{object_id}"),
        object_id: object_id.to_string(),
        domain_id: "domain".to_string(),
        proposition_id: None,
        scope_id: scope.map(str::to_string),
        anchor_id: None,
        evidence_id: None,
        decision_kind: "architecture".to_string(),
        payload: DecisionPayload {
            summary: summary.to_string(),
            rationale: format!("under {} {object_id}", scope.unwrap_or("no scope")),
        },
        source_kind: "fixture".to_string(),
        source_id: object_id.to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    })?;
    Ok(())
}

/// The decisions of `written` that stand under one of `scopes` at `as_of`, and hold the needle unless `whatever`,
/// in serving order: the newer commit first, then the lower id.
fn expected(written: &[Row], scopes: &[&str], as_of: i64, whatever: bool) -> Vec<(i64, String)> {
    let stands = |row: &&Row| {
        row.created <= as_of
            && row.retired.is_none_or(|retired| retired > as_of)
            && row.scope.is_some_and(|scope| scopes.contains(&scope))
            && (whatever || row.needle)
    };
    let mut rows: Vec<(i64, String)> = (written.iter().filter(stands))
        .map(|row| (row.created, row.object_id.clone()))
        .collect();
    rows.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| left.1.cmp(&right.1)));
    rows
}

/// A walk with no bound.
const UNBOUNDED: WalkBounds = WalkBounds {
    decisions: usize::MAX,
    payload_bytes: u64::MAX,
    largest_payload: u64::MAX,
};

/// One walk of `store` for `reader` and the payloads its test was handed, in their byte order.
fn walk(
    store: &KernelStore,
    reader: &ProjectScope,
    as_of: i64,
    after: Option<&(i64, String)>,
    bounds: WalkBounds,
) -> Result<(MatchingDecisions, Vec<String>), KernelError> {
    let handed = RefCell::new(Vec::new());
    let mut keeps = |_: &str, payload: &[u8]| {
        let text = String::from_utf8(payload.to_vec()).unwrap();
        let needle = text.contains("needle");
        handed.borrow_mut().push(text);
        needle
    };
    let after = after.map(|(created_commit_seq, object_id)| ServingPosition {
        created_commit_seq: *created_commit_seq,
        object_id,
    });
    let found = store.matching_decisions_within_budget(
        as_of,
        after,
        ALPHA,
        reader,
        None,
        &ScopeListSlot::default(),
        bounds,
        &mut keeps,
        &EvalBudget::unbounded(),
    )?;
    let mut handed = handed.into_inner();
    handed.sort();
    Ok((found, handed))
}

/// The same walk by the commit index where two scopes are admitted, as the default branch's tip makes it, and by the
/// scopes' rows. Both are served, equal in their candidates, their cut, their tip and the payloads tested, or both
/// fail with the same error.
fn either(
    store: &KernelStore,
    reader: &ProjectScope,
    as_of: i64,
    after: Option<&(i64, String)>,
    bounds: WalkBounds,
    what: &str,
) -> Result<(MatchingDecisions, MatchingDecisions), KernelError> {
    set_merged_matching_walk(false);
    let by_commits = walk(store, reader, as_of, after, bounds);
    set_merged_matching_walk(true);
    let by_rows = walk(store, reader, as_of, after, bounds);
    set_merged_matching_walk(false);
    match (by_commits, by_rows) {
        (Ok((by_commits, tested_by_commits)), Ok((by_rows, tested_by_rows))) => {
            assert_eq!(by_rows.candidates, by_commits.candidates, "{what}");
            assert_eq!(
                (by_rows.cut, by_rows.tip),
                (by_commits.cut, by_commits.tip),
                "{what}"
            );
            assert_eq!(tested_by_rows, tested_by_commits, "{what}");
            Ok((by_commits, by_rows))
        }
        (Err(by_commits), Err(by_rows)) => {
            assert_eq!(by_rows, by_commits, "{what}");
            Err(by_rows)
        }
        (by_commits, by_rows) => {
            let served = |walk: Result<(MatchingDecisions, Vec<String>), KernelError>| {
                walk.map(|(found, _)| ids(&found))
            };
            panic!(
                "{what}: by the commits {:?}, by the rows {:?}",
                served(by_commits),
                served(by_rows)
            )
        }
    }
}

/// [`either`] of a walk that is served.
fn both(
    store: &KernelStore,
    reader: &ProjectScope,
    as_of: i64,
    after: Option<&(i64, String)>,
    bounds: WalkBounds,
    what: &str,
) -> (MatchingDecisions, MatchingDecisions) {
    either(store, reader, as_of, after, bounds, what)
        .unwrap_or_else(|error| panic!("{what}: {error:?}"))
}

/// The creating commit and object id of each candidate of a walk.
fn ids(found: &MatchingDecisions) -> Vec<(i64, String)> {
    found
        .candidates
        .iter()
        .map(|candidate| (candidate.created_commit_seq, candidate.object_id.clone()))
        .collect()
}

/// The setting that the tests switch is the process's, so they take turns.
static TURN: Mutex<()> = Mutex::new(());

/// The stores of the test, one a seed.
const STORES: u64 = 120;

/// Over [`STORES`] generated stores and four readers (no principal, each of the two principals, and one with no scope of
/// its own), at the tip and at an older snapshot: a walk with no bound lists what the written rows give, in both forms;
/// so does one that goes on behind a candidate and behind a commit; the pages of a walk bounded in its decisions or
/// its payload bytes, laid one behind the other, give that list too, each page equal in both forms; and a walk that
/// reads no payload lists every decision of the reader's scopes. A principal with rows of its own is walked by the
/// commit index in the one form and by its two scopes' rows in the other.
///
/// Rejects a merged walk that takes the scopes one behind the other, which lists a commit's rows twice over or out of
/// serving order; one that ends at the first scope's last row; one that lists a row of another principal or of the
/// other project; one that judges a retirement at the tip and not at the snapshot; and one whose bounds count
/// otherwise than the walk by the commits, which cuts a page at another commit.
#[test]
fn a_walk_of_two_scopes_by_their_rows_answers_as_the_walk_by_the_commits_does() {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let (mut merged, mut paged) = (0, 0);
    for seed in 1..=STORES {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), seed);
        let tip = store.tip().unwrap();
        let mut draws = Draws(seed ^ 0x5eed_5eed);
        let everyone = ProjectScope::new(ALPHA_DIGEST).unwrap();
        let readers = [
            (everyone.clone(), vec![SHARED]),
            (
                everyone.clone().with_entity("principal:hers"),
                vec![SHARED, HERS],
            ),
            (
                everyone.clone().with_entity("principal:his"),
                vec![SHARED, HIS],
            ),
            (
                everyone.clone().with_entity("principal:nobody"),
                vec![SHARED],
            ),
        ];
        for (reader, scopes) in &readers {
            for as_of in [tip, 2 + draws.below(tip as u64 - 1) as i64] {
                let what = format!("seed {seed}, scopes {scopes:?}, at {as_of} of {tip}");
                let listed = expected(&written, scopes, as_of, false);
                let (by_commits, by_rows) = both(&store, reader, as_of, None, UNBOUNDED, &what);
                assert_eq!(ids(&by_rows), listed, "{what}");
                assert_eq!(by_rows.cut, None, "{what}");
                // Two scopes are walked as one list only where the store holds a scope of the reader's own.
                let own = scopes.len() == 2;
                assert_eq!(
                    (by_commits.by_scope, by_rows.by_scope),
                    (!own, true),
                    "{what}"
                );
                merged += usize::from(own && !listed.is_empty());

                // Behind one of the candidates, and behind a commit whole.
                if !listed.is_empty() {
                    let position = draws.below(listed.len() as u64) as usize;
                    let after = &listed[position];
                    let (_, behind) = both(&store, reader, as_of, Some(after), UNBOUNDED, &what);
                    assert_eq!(
                        ids(&behind),
                        listed[position + 1..],
                        "{what} behind {after:?}"
                    );
                    let commit = (after.0, String::new());
                    let (_, from) = both(&store, reader, as_of, Some(&commit), UNBOUNDED, &what);
                    let older: Vec<_> = (listed.iter().filter(|row| row.0 <= after.0))
                        .cloned()
                        .collect();
                    assert_eq!(ids(&from), older, "{what} from commit {}", after.0);
                }

                // Page by page, under a bound on the decisions tested and under one on their payload bytes.
                let bounds = [
                    WalkBounds {
                        decisions: 1 + draws.below(4) as usize,
                        ..UNBOUNDED
                    },
                    WalkBounds {
                        payload_bytes: 40 + draws.below(200),
                        ..UNBOUNDED
                    },
                ];
                for bounds in bounds {
                    let (mut pages, mut after) = (Vec::new(), None);
                    for page in 0.. {
                        assert!(
                            page <= written.len(),
                            "{what}: the pages of {bounds:?} do not end"
                        );
                        let (_, found) = both(&store, reader, as_of, after.as_ref(), bounds, &what);
                        pages.extend(ids(&found));
                        let Some(cut) = found.cut else { break };
                        paged += usize::from(own);
                        // The position a pager sends behind a walk that its bound ended: the commit it ended before.
                        after = Some((cut, String::new()));
                    }
                    assert_eq!(pages, listed, "{what} under {bounds:?}");
                }

                // A payload longer than the walk reads is a candidate whatever it holds.
                let unread = WalkBounds {
                    largest_payload: 8,
                    ..UNBOUNDED
                };
                let (_, all) = both(&store, reader, as_of, None, unread, &what);
                assert_eq!(ids(&all), expected(&written, scopes, as_of, true), "{what}");
            }
        }
    }
    // The stores did exercise the merged walk and its cuts.
    assert!(
        merged >= 100 && paged >= 100,
        "{merged} merged walks, {paged} cuts"
    );
}

/// A store of `shared` scopes of the project with no principal, `scope-shared-0` and on, the scopes of the two
/// principals and the other project's scope, with one decision under each, all in one commit and all holding the
/// needle.
fn store_of_scopes(root: &std::path::Path, shared: usize) -> KernelStore {
    let store = KernelStore::open(root).unwrap();
    let names: Vec<String> = (0..shared)
        .map(|index| format!("{SHARED}-{index}"))
        .chain([HERS, HIS, BETA].map(str::to_string))
        .collect();
    store
        .commit(intent("scopes"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain".to_string(),
                object_id: "domain-object".to_string(),
                name: "fixture".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            for name in &names[..shared] {
                envelope.insert_scope(scope(name, ALPHA_DIGEST, None))?;
            }
            envelope.insert_scope(scope(HERS, ALPHA_DIGEST, Some("hers")))?;
            envelope.insert_scope(scope(HIS, ALPHA_DIGEST, Some("his")))?;
            envelope.insert_scope(scope(BETA, BETA_DIGEST, None))?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("rows"), |envelope| {
            for name in &names {
                insert(envelope, &format!("object-{name}"), Some(name), true)?;
            }
            Ok(String::new())
        })
        .unwrap();
    store
}

/// The ids of the candidates of `reader`'s walk of `store` at its tip in both forms, which are equal, and whether the
/// merged form read the scopes' rows.
fn listed_by(store: &KernelStore, reader: &ProjectScope, what: &str) -> (Vec<String>, bool) {
    let tip = store.tip().unwrap();
    let (by_commits, by_rows) = both(store, reader, tip, None, UNBOUNDED, what);
    assert!(
        !by_commits.by_scope,
        "{what}: the tip walks it by the commits"
    );
    let ids = ids(&by_rows).into_iter().map(|(_, id)| id).collect();
    (ids, by_rows.by_scope)
}

/// Where the project has no shared scope and two principals have one each, a reader with no scope of its own is
/// admitted to neither: the walk by the commits steps over the whole store to list nothing, and the merged walk
/// lists nothing and reads no commit. Up to eight admitted scopes are read as one list, and nine by the commits,
/// with the same candidates.
///
/// Rejects a merged form that reads the rows of a scope the reader is not admitted to, which lists a principal's
/// row for the reader with none, and one that takes a list of no admitted scope for an empty store's.
#[test]
fn a_list_with_no_admitted_scope_is_walked_by_no_commit_and_nine_scopes_by_the_commits() {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let root = tempfile::tempdir().unwrap();
    let store = store_of_scopes(root.path(), 0);
    let everyone = ProjectScope::new(ALPHA_DIGEST).unwrap();
    let nobody = everyone.clone().with_entity("principal:nobody");
    for (reader, what) in [(&everyone, "no principal"), (&nobody, "a third principal")] {
        assert_eq!(
            listed_by(&store, reader, what),
            (Vec::new(), true),
            "{what}"
        );
    }
    for (shared, by_rows) in [(2, true), (8, true), (9, false)] {
        let root = tempfile::tempdir().unwrap();
        let store = store_of_scopes(root.path(), shared);
        let expected: Vec<String> = (0..shared)
            .map(|index| format!("object-{SHARED}-{index}"))
            .collect();
        let what = format!("{shared} shared scopes");
        assert_eq!(
            listed_by(&store, &everyone, &what),
            (expected, by_rows),
            "{what}"
        );
    }
}

/// A scope of the list whose terms do not load fails a walk that lists one of its decisions, in both forms, and no
/// other: a walk that its bound ends before that decision's commit is served, and so is one that goes on behind the
/// commit. The store holds one commit with a decision under each of two shared scopes, and behind it two commits of
/// two decisions each under the first scope alone; the second scope's terms are then damaged.
///
/// Rejects a merged form that judges a scope before it enters the commit of that scope's row: under a bound of two
/// decisions the walk tests the newest commit, lists the one behind it, and ends before that one where it meets
/// the oldest commit, whose first row by the table's order is the damaged scope's; judged there, the walk fails
/// where the walk by the commits is served. Rejects as well one that reads a scope's rows and never judges it,
/// which is served the damaged scope's decision.
#[test]
fn a_scope_whose_terms_do_not_load_fails_the_walk_that_lists_its_decision_and_no_other() {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let root = tempfile::tempdir().unwrap();
    let store = store_of_scopes(root.path(), 2);
    let oldest = store.tip().unwrap();
    let mut later = Vec::new();
    for commit in ["later-1", "later-2"] {
        let objects = [format!("object-{commit}-a"), format!("object-{commit}-b")];
        store
            .commit(intent(commit), |envelope| {
                for object in &objects {
                    insert(envelope, object, Some(&format!("{SHARED}-0")), true)?;
                }
                Ok(String::new())
            })
            .unwrap();
        later.push((store.tip().unwrap(), objects));
    }
    let damaged = format!("{SHARED}-1");
    let changed = rusqlite::Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,set_values)
             VALUES(?1,(SELECT MAX(ordinal)+1 FROM scope_term WHERE scope_id=?1),
                    'branch','set',CAST('not json' AS BLOB))",
            [&damaged],
        )
        .unwrap();
    assert_eq!(changed, 1);
    let everyone = ProjectScope::new(ALPHA_DIGEST).unwrap();
    let tip = store.tip().unwrap();
    let whole = either(&store, &everyone, tip, None, UNBOUNDED, "no bound");
    assert_eq!(whole.err(), Some(KernelError::CorruptCanonicalRow));

    let two = WalkBounds {
        decisions: 2,
        ..UNBOUNDED
    };
    let (_, bounded) = both(&store, &everyone, tip, None, two, "two decisions");
    let (newest, objects) = &later[1];
    let tested: Vec<(i64, String)> = objects.iter().cloned().map(|id| (*newest, id)).collect();
    assert_eq!((ids(&bounded), bounded.cut), (tested, Some(later[0].0)));
    assert!(
        bounded.by_scope,
        "the two scopes' rows were read as one list"
    );

    let behind = (oldest, "object-zzzz".to_string());
    let (_, served) = both(&store, &everyone, tip, Some(&behind), UNBOUNDED, "behind");
    assert_eq!((ids(&served), served.by_scope), (Vec::new(), true));
}

/// A row that stands out of the order of the commits sends the merged walk to the commit index, as it sends the walk
/// of one scope, and the candidates are those that the rows give. The store holds two shared scopes with one decision
/// each in one commit and two later commits of two decisions under the first scope; the newest decision is then given
/// the oldest commit, by a write that the kernel's own writer never makes.
///
/// Rejects a merged walk that trusts the order of the rows: it lists the moved decision in the newest commit's
/// place, ahead of decisions of newer commits, or leaves it out where it ends at a snapshot between the two.
#[test]
fn a_row_out_of_the_order_of_the_commits_sends_the_merged_walk_to_the_commit_index() {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let root = tempfile::tempdir().unwrap();
    let store = store_of_scopes(root.path(), 2);
    let oldest = store.tip().unwrap();
    let mut later = Vec::new();
    for commit in ["later-1", "later-2"] {
        let objects = [format!("object-{commit}-a"), format!("object-{commit}-b")];
        store
            .commit(intent(commit), |envelope| {
                for object in &objects {
                    insert(envelope, object, Some(&format!("{SHARED}-0")), true)?;
                }
                Ok(String::new())
            })
            .unwrap();
        later.push((store.tip().unwrap(), objects));
    }
    let moved = "object-later-2-b";
    let changed = rusqlite::Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE decisions SET created_commit_seq=?1 WHERE object_id=?2",
            rusqlite::params![oldest, moved],
        )
        .unwrap();
    assert_eq!(changed, 1);
    let everyone = ProjectScope::new(ALPHA_DIGEST).unwrap();
    // By hand: the newest commit keeps one decision, the one behind it two, and the oldest holds the moved one
    // beside the two shared scopes' own, in the order of their ids.
    let by_hand = vec![
        (later[1].0, "object-later-2-a".to_string()),
        (later[0].0, "object-later-1-a".to_string()),
        (later[0].0, "object-later-1-b".to_string()),
        (oldest, moved.to_string()),
        (oldest, format!("object-{SHARED}-0")),
        (oldest, format!("object-{SHARED}-1")),
    ];
    for (as_of, listed) in [
        (store.tip().unwrap(), &by_hand[..]),
        (later[0].0, &by_hand[1..]),
    ] {
        let what = format!("at {as_of}");
        let (_, by_rows) = both(&store, &everyone, as_of, None, UNBOUNDED, &what);
        assert_eq!(
            (ids(&by_rows), by_rows.by_scope),
            (listed.to_vec(), false),
            "{what}"
        );
    }
}
