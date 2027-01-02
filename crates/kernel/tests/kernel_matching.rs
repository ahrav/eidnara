//! The walk of a matching page read: `KernelStore::matching_decisions_within_budget`. Each test holds the walk to
//! a list worked from the rows the test wrote: which decisions hold the needle, under which scope, and in which
//! commit.

#![cfg(feature = "test-support")]

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use kernel::applicability::EvalBudget;
use kernel::{
    AdmissionEvent, AdmissionRequest, CommitIntent, DecisionPayload, DecisionSpec, Dimension,
    DomainSpec, Envelope, EventKind, KernelError, KernelStore, MatchingDecisions, ProjectScope,
    ScopeListSlot, ScopeSpec, ScopeTermFilter, ScopeTermSpec, Sensitivity, ServingPosition,
    SourceClass, Surface, TaintClass, WalkBounds,
};
use rusqlite::config::DbConfig;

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
        terms: vec![ScopeTermSpec {
            dimension: "project".to_string(),
            operator: "exact".to_string(),
            exact_value: Some(project.to_string()),
            ..ScopeTermSpec::default()
        }],
    }
}

/// The project digests of the two projects of the store, `alpha` and `beta`.
const ALPHA_DIGEST: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const BETA_DIGEST: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// The scope of the decision `row` of commit `commit`: one of the scopes of the project `alpha`, of which the store
/// holds `alphas`, one to three, one of `beta`, and none for every seventh row. Four rows of a commit stand under
/// `alpha`'s scopes, however many those are.
fn scope_of(commit: usize, row: usize, alphas: usize) -> Option<&'static str> {
    match (commit + row) % 7 {
        0 => None,
        3 if alphas > 2 => Some("scope-a3"),
        1..=3 => Some("scope-a"),
        4 if alphas > 1 => Some("scope-a2"),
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

/// The rationale [`store`] writes for the decision `object`: its scope, so a test sees whose payload a walk tested,
/// and its id, so a test tells two payloads apart.
fn rationale(scope: Option<&str>, object: &str) -> String {
    format!("under {} {object}", scope.unwrap_or("no scope"))
}

/// One decision a store was written with: its creating commit sequence, the commit that retired it, where one did,
/// its id, its scope and whether it holds the needle.
struct Row {
    created: i64,
    retired: Option<i64>,
    object_id: String,
    scope: Option<&'static str>,
    needle: bool,
}

/// A store of a domain and scopes alone: `alphas` scopes of `alpha`, one to three (`scope-a`, `scope-a2` and
/// `scope-a3`), and `beta`'s `scope-b`.
fn store_of_no_decision(root: &std::path::Path, alphas: usize) -> KernelStore {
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
            for scope_id in &["scope-a", "scope-a2", "scope-a3"][..alphas] {
                envelope.insert_scope(project_scope(scope_id, ALPHA_DIGEST))?;
            }
            envelope.insert_scope(project_scope("scope-b", BETA_DIGEST))?;
            Ok(String::new())
        })
        .unwrap();
    store
}

/// A store of [`COMMITS`] commits behind its domain and scopes, `alphas` of them of the project `alpha`, and each
/// decision it holds, in the order written. Each payload's rationale is [`rationale`]'s. Each is
/// admitted, as the daemon admits what it writes, and served.
fn store(root: &std::path::Path, alphas: usize) -> (KernelStore, Vec<Row>) {
    let store = store_of_no_decision(root, alphas);
    let mut written = Vec::new();
    for commit in 0..COMMITS {
        store
            .commit(intent(&format!("rows-{commit}")), |envelope| {
                for row in 0..COMMIT_ROWS {
                    let object = object_id(commit, row);
                    let scope = scope_of(commit, row, alphas);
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
                            rationale: rationale(scope, &object),
                        },
                        source_kind: "fixture".to_string(),
                        source_id: object.clone(),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                    })?;
                    envelope.record_admission(judged(&object, EventKind::Other, None))?;
                }
                Ok(String::new())
            })
            .unwrap();
        let created = store.tip().unwrap();
        for row in 0..COMMIT_ROWS {
            written.push(Row {
                created,
                retired: None,
                object_id: object_id(commit, row),
                scope: scope_of(commit, row, alphas),
                needle: holds_needle(commit, row),
            });
        }
        if commit % 3 == 1 {
            commit_beta(&store, commit);
        }
    }
    (store, written)
}

/// A commit of `beta`'s alone, whose decisions all hold the needle and are left out of the rows written.
fn commit_beta(store: &KernelStore, commit: usize) {
    store
        .commit(intent(&format!("beta-{commit}")), |envelope| {
            for row in 0..3 {
                let object = format!("beta-{commit:02}-{row}");
                envelope.insert_decision(DecisionSpec {
                    decision_id: format!("decision-{object}"),
                    object_id: object.clone(),
                    domain_id: "domain".to_string(),
                    proposition_id: None,
                    scope_id: Some("scope-b".to_string()),
                    anchor_id: None,
                    evidence_id: None,
                    decision_kind: "architecture".to_string(),
                    payload: DecisionPayload {
                        summary: "the needle of beta".to_string(),
                        rationale: "under scope-b".to_string(),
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
    value: ALPHA_DIGEST,
};

fn of_alpha(scope: Option<&str>) -> bool {
    matches!(scope, Some("scope-a" | "scope-a2" | "scope-a3"))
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
    let bounds = WalkBounds {
        decisions: most,
        ..UNBOUNDED
    };
    walk_within(store, as_of, after, own_scope, bounds)
}

/// The bounds of a walk that ends at the oldest decision alone and reads every payload.
const UNBOUNDED: WalkBounds = WalkBounds {
    decisions: usize::MAX,
    payload_bytes: u64::MAX,
    largest_payload: u64::MAX,
};

/// [`walk`] under each of a walk's bounds.
fn walk_within(
    store: &KernelStore,
    as_of: i64,
    after: Option<(i64, &str)>,
    own_scope: Option<&str>,
    bounds: WalkBounds,
) -> Result<(MatchingDecisions, Vec<String>), kernel::KernelError> {
    let everyone = ProjectScope::new(ALPHA_DIGEST).unwrap();
    let (found, handed) = walk_by(store, &everyone, as_of, after, own_scope, bounds)?;
    let payloads = handed.into_iter().map(|(_, payload)| payload);
    Ok((found, payloads.collect()))
}

/// [`walk_within`] for `reader`, who names `alpha` with a principal or with none, with each payload its test was
/// handed beside the object id it was handed with.
fn walk_by(
    store: &KernelStore,
    reader: &ProjectScope,
    as_of: i64,
    after: Option<(i64, &str)>,
    own_scope: Option<&str>,
    bounds: WalkBounds,
) -> Result<(MatchingDecisions, Vec<(String, String)>), kernel::KernelError> {
    let handed = RefCell::new(Vec::new());
    let mut keeps = |object_id: &str, payload: &[u8]| {
        let text = String::from_utf8(payload.to_vec()).unwrap();
        let needle = text.contains("needle");
        handed.borrow_mut().push((object_id.to_string(), text));
        needle
    };
    let found = store.matching_decisions_within_budget(
        as_of,
        after.map(|(created_commit_seq, object_id)| ServingPosition {
            created_commit_seq,
            object_id,
        }),
        ALPHA,
        reader,
        own_scope,
        &ScopeListSlot::default(),
        bounds,
        &mut keeps,
        &EvalBudget::unbounded(),
    )?;
    Ok((found, handed.into_inner()))
}

/// The creating commit and object id of each candidate of a walk.
fn ids(found: &MatchingDecisions) -> Vec<(i64, String)> {
    found
        .candidates
        .iter()
        .map(|candidate| (candidate.created_commit_seq, candidate.object_id.clone()))
        .collect()
}

/// The written decisions the walk tests at `as_of`: those of `alpha`'s scopes.
fn tested_at(written: &[Row], as_of: i64) -> usize {
    written
        .iter()
        .filter(|row| row.created <= as_of && of_alpha(row.scope))
        .count()
}

/// Under a term one or two scopes can match, the walk reads those scopes' rows alone and hands its test no payload
/// of another scope; under a term three scopes can match, it reads by commits and tests the decisions of those
/// three scopes alone. Either way it lists the decisions that hold the needle in serving order, each commit's sorted by
/// id against the order written, and a snapshot older than the tip leaves the later commits out.
#[test]
fn the_candidates_are_the_matching_scopes_decisions_that_hold_the_needle_in_serving_order() {
    for alphas in 1..=3 {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), alphas);
        let tip = store.tip().unwrap();
        let middle = written[5 * COMMIT_ROWS].created;
        for as_of in [tip, middle] {
            let (found, handed) = walk(&store, as_of, None, None, usize::MAX).unwrap();
            assert_eq!(
                found.by_scope,
                alphas < 3,
                "one or two scopes are read by their own rows"
            );
            assert_eq!(found.cut, None);
            assert_eq!(ids(&found), expected(&written, as_of));
            assert_eq!(handed.len(), tested_at(&written, as_of));
            let behind_the_tip = walk(&store, as_of, Some((tip, "")), None, usize::MAX).unwrap();
            assert_eq!(
                ids(&behind_the_tip.0),
                expected(&written, as_of),
                "a position past the snapshot"
            );
            assert!(
                handed
                    .iter()
                    .all(|payload| payload.contains("under scope-a")),
                "a payload of another scope was tested: {handed:?}"
            );
            assert!(
                found.candidates.iter().all(|candidate| {
                    let scope = written
                        .iter()
                        .find(|row| row.object_id == candidate.object_id)
                        .and_then(|row| row.scope)
                        .unwrap();
                    let stored = serde_json::to_vec(&DecisionPayload {
                        summary: "a line with the needle in it".to_string(),
                        rationale: rationale(Some(scope), &candidate.object_id),
                    })
                    .unwrap();
                    candidate.payload_bytes == stored.len() as u64
                }),
                "each candidate carries the bytes of its stored payload"
            );
        }
    }
}

/// Walks that go on behind each cut list every candidate once, in order. Each walk tests whole commits, at most
/// its bound of decisions unless its first commit alone holds more, and ends before the commit that would pass the
/// bound, which it names; the last walk tests the oldest commit. Each commit holds four decisions of `alpha`'s
/// scopes, so a bound of 8 is met exactly by two commits, which a walk tests both: a wrong walk that is cut before
/// a commit that brings it to its bound tests one.
#[test]
fn walks_that_go_on_behind_each_cut_list_each_candidate_once() {
    for alphas in 1..=3 {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), alphas);
        let tip = store.tip().unwrap();
        let all = expected(&written, tip);
        let per_commit = |created: i64| {
            written
                .iter()
                .filter(|row| row.created == created && of_alpha(row.scope))
                .count()
        };
        for most in [0, 1, 4, 5, 8, 9, 10, 100] {
            let mut listed: Vec<(i64, String)> = Vec::new();
            let mut after: Option<i64> = None;
            let mut walks = 0;
            loop {
                let (found, handed) =
                    walk(&store, tip, after.map(|cut| (cut, "")), None, most).unwrap();
                walks += 1;
                assert_eq!(found.by_scope, alphas < 3);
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
                    handed.len(),
                    whole,
                    "a walk tests its commits whole ({most})"
                );
                let first = commits.last().map_or(0, |&created| per_commit(created));
                assert!(
                    handed.len() <= most.max(first),
                    "{} tested past the bound {most}",
                    handed.len()
                );
                if let Some(cut) = found.cut {
                    assert!(
                        handed.len() + per_commit(cut) > most,
                        "the cut commit fits the bound ({most})"
                    );
                    assert!(
                        per_commit(cut) > 0,
                        "the cut names a commit of beta's alone"
                    );
                    assert!(cut < newest, "the walk makes no progress ({most})");
                }
                listed.extend(ids(&found));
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

/// A walk whose tested payloads have passed its bound in bytes ends before the next commit it would test, which it
/// names, ahead of its bound of decisions; a first commit that alone passes the bound is tested whole, and payloads
/// that meet the bound exactly do not end it. Walks that go on behind each cut list every candidate once. The commits
/// each walk tests are worked from the texts the test wrote.
#[test]
fn a_walk_ends_before_the_next_commit_once_its_payloads_pass_the_byte_bound() {
    for alphas in 1..=3 {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), alphas);
        let tip = store.tip().unwrap();
        // The payload bytes of alpha's decisions in each commit that holds one, newest first.
        let mut commits: Vec<(i64, u64)> = Vec::new();
        for row in written.iter().rev().filter(|row| of_alpha(row.scope)) {
            let summary = if row.needle {
                "a line with the needle in it"
            } else {
                "a line without it"
            };
            let payload = DecisionPayload {
                summary: summary.to_string(),
                rationale: rationale(row.scope, &row.object_id),
            };
            let bytes = serde_json::to_vec(&payload).unwrap().len() as u64;
            match commits.last_mut() {
                Some((created, sum)) if *created == row.created => *sum += bytes,
                _ => commits.push((row.created, bytes)),
            }
        }
        let first_two = commits[0].1 + commits[1].1;
        for most_bytes in [0, commits[0].1, first_two - 1, first_two, u64::MAX] {
            let mut listed: Vec<(i64, String)> = Vec::new();
            let mut left = &commits[..];
            let mut after: Option<i64> = None;
            while !left.is_empty() {
                let mut tested = 0;
                let mut bytes = 0;
                while tested < left.len() && (tested == 0 || bytes <= most_bytes) {
                    bytes += left[tested].1;
                    tested += 1;
                }
                let position = after.map(|cut| (cut, ""));
                let bounds = WalkBounds {
                    payload_bytes: most_bytes,
                    ..UNBOUNDED
                };
                let (found, handed) = walk_within(&store, tip, position, None, bounds).unwrap();
                let cut = left.get(tested).map(|(created, _)| *created);
                assert_eq!(found.cut, cut, "{most_bytes} bytes behind {after:?}");
                let handed_bytes: usize = handed.iter().map(String::len).sum();
                assert_eq!(
                    handed_bytes as u64, bytes,
                    "{most_bytes} bytes behind {after:?}"
                );
                listed.extend(ids(&found));
                after = cut;
                left = &left[tested..];
            }
            assert_eq!(listed, expected(&written, tip), "{most_bytes} bytes");
        }
    }
}

/// A payload longer than the walk's bound on one payload is not read: its decision is a candidate with the length of
/// its payload, whatever the walk's test would say, and a payload at the bound is read and tested. The bound here is
/// the longest payload without the needle, so each decision that holds it is a candidate no test was handed. An
/// unread payload counts toward the walk's bound in bytes: under a bound one byte short of the newest commit's
/// payloads, unread ones among them, the walk ends behind that commit.
#[test]
fn a_payload_past_the_longest_one_the_walk_reads_is_a_candidate_untested() {
    for alphas in 1..=3 {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), alphas);
        let tip = store.tip().unwrap();
        let bytes = |scope: &str, summary: &str| {
            // Every id has the length of this one.
            let rationale = rationale(Some(scope), &object_id(0, 0));
            let summary = summary.to_string();
            let payload = DecisionPayload { summary, rationale };
            serde_json::to_vec(&payload).unwrap().len() as u64
        };
        let longest_scope = if alphas > 1 { "scope-a2" } else { "scope-a" };
        let bounds = WalkBounds {
            largest_payload: bytes(longest_scope, "a line without it"),
            ..UNBOUNDED
        };
        let (found, handed) = walk_within(&store, tip, None, None, bounds).unwrap();
        assert_eq!(ids(&found), expected(&written, tip));
        for candidate in &found.candidates {
            let row = (written.iter()).find(|row| row.object_id == candidate.object_id);
            let scope = row.and_then(|row| row.scope).unwrap();
            let stored = bytes(scope, "a line with the needle in it");
            assert_eq!(candidate.payload_bytes, stored);
        }
        assert_eq!(
            handed.len(),
            tested_at(&written, tip) - found.candidates.len()
        );
        assert!(handed.iter().all(|payload| !payload.contains("needle")));

        let mut commits: Vec<i64> = (written.iter())
            .filter(|row| of_alpha(row.scope))
            .map(|row| row.created)
            .collect();
        commits.dedup();
        let [.., second_newest, newest] = commits[..] else {
            panic!("two commits of alpha's decisions");
        };
        let of_newest: Vec<&Row> = (written.iter())
            .filter(|row| row.created == newest && of_alpha(row.scope))
            .collect();
        assert!(of_newest.iter().any(|row| row.needle), "an unread payload");
        let summary = |row: &Row| match row.needle {
            true => "a line with the needle in it",
            false => "a line without it",
        };
        let stored: u64 = (of_newest.iter())
            .map(|row| bytes(row.scope.unwrap(), summary(row)))
            .sum();
        let bounds = WalkBounds {
            payload_bytes: stored - 1,
            ..bounds
        };
        let (found, _) = walk_within(&store, tip, None, None, bounds).unwrap();
        assert_eq!(found.cut, Some(second_newest));
    }
}

/// A candidate carries the bytes of the texts a page serves for its row (its kind, its scope, and its registry row's
/// id, kind, domain, source kind and lineage) apart from those of the ids no row serves (its decision's,
/// proposition's, anchor's and evidence's, and the decision's copies of the object's and scope's), each counted in
/// bytes, where some hold more bytes than characters. Worked by hand: `ééé` 6, `scope-a` 7, `öbject` 7, `decision` 8, `domain` 6,
/// `fixture` 7 and `línea` 6; `décision` 9, `pé` 3, `á` 2, `e` 1, and `öbject` 7 and `scope-a` 7 again.
#[test]
fn a_candidate_carries_the_bytes_of_its_served_texts_and_of_its_unserved_ids() {
    let root = tempfile::tempdir().unwrap();
    let (store, _) = store(root.path(), 1);
    let spec = DecisionSpec {
        decision_id: "décision".to_string(),
        object_id: "öbject".to_string(),
        domain_id: "domain".to_string(),
        proposition_id: None,
        scope_id: Some("scope-a".to_string()),
        anchor_id: None,
        evidence_id: None,
        decision_kind: "ééé".to_string(),
        payload: DecisionPayload {
            summary: "a needle".to_string(),
            rationale: String::new(),
        },
        source_kind: "fixture".to_string(),
        source_id: "línea".to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    };
    store
        .commit(intent("texts"), |envelope| {
            envelope.insert_decision(spec)?;
            envelope.record_admission(judged("öbject", EventKind::Other, None))?;
            Ok(String::new())
        })
        .unwrap();
    let connection = connection(root.path());
    connection
        .pragma_update(None, "foreign_keys", false)
        .unwrap();
    let ids = "UPDATE decisions SET proposition_id='pé',anchor_id='á',evidence_id='e'
               WHERE object_id='öbject'";
    assert_eq!(connection.execute(ids, []).unwrap(), 1);
    let (found, _) = walk(&store, store.tip().unwrap(), None, None, 1).unwrap();
    let texts: Vec<(&str, u64, u64)> = (found.candidates.iter())
        .map(|found| {
            (
                found.object_id.as_str(),
                found.text_bytes,
                found.unserved_bytes,
            )
        })
        .collect();
    assert_eq!(texts, [("öbject", 47, 29)]);
}

/// A walk that starts inside a commit lists the candidates of that commit behind the position alone, and never the
/// position's own row.
#[test]
fn a_walk_behind_a_position_inside_a_commit_lists_the_rest_of_the_commit() {
    for alphas in 1..=3 {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), alphas);
        let tip = store.tip().unwrap();
        let all = expected(&written, tip);
        for (position, (created, object_id)) in all.iter().enumerate() {
            let (found, _) =
                walk(&store, tip, Some((*created, object_id)), None, usize::MAX).unwrap();
            assert_eq!(ids(&found), all[position + 1..], "behind {object_id}");
        }
    }
}

/// The walk checks the own scope it is passed, as a page's first chunk does, whether or not it tests a decision of
/// it: an own scope with no decision whose stored term does not decode fails the walk, where a walk passed no own
/// scope, or one the store does not hold, lists the candidates.
#[test]
fn a_walk_checks_the_own_scope_it_is_passed() {
    let root = tempfile::tempdir().unwrap();
    let (store, written) = store(root.path(), 1);
    store
        .commit(intent("own"), |envelope| {
            envelope.insert_scope(project_scope("scope-own", ALPHA_DIGEST))?;
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    let listed = |own_scope: Option<&str>| {
        walk(&store, tip, None, own_scope, usize::MAX).map(|(found, _)| ids(&found))
    };
    let all = expected(&written, tip);
    assert_eq!(listed(Some("scope-own")).unwrap(), all);
    let changed = connection(root.path())
        .execute(
            "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,set_values)
             VALUES('scope-own',(SELECT MAX(ordinal)+1 FROM scope_term WHERE scope_id='scope-own'),
                    'branch','set',CAST('not json' AS BLOB))",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);
    assert!(matches!(
        listed(Some("scope-own")),
        Err(kernel::KernelError::CorruptCanonicalRow)
    ));
    assert_eq!(listed(None).unwrap(), all);
    assert_eq!(listed(Some("absent")).unwrap(), all);
}

fn connection(root: &std::path::Path) -> rusqlite::Connection {
    rusqlite::Connection::open(root.join("kernel.sqlite")).unwrap()
}

/// The order a walk of the scopes' rows rests on holds in the stores the kernel writes: the table's rows stand in the
/// order of their commits.
#[test]
fn the_kernel_writes_decisions_in_the_order_of_their_commits() {
    for alphas in 1..=3 {
        let root = tempfile::tempdir().unwrap();
        let (_store, written) = store(root.path(), alphas);
        let stored: Vec<(i64, String)> = connection(root.path())
            .prepare("SELECT created_commit_seq,object_id FROM decisions ORDER BY rowid")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert!(stored.windows(2).all(|pair| pair[0].0 <= pair[1].0));
        let ours: Vec<(i64, String)> = stored
            .into_iter()
            .filter(|(_, object_id)| object_id.starts_with("object-"))
            .collect();
        let rows: Vec<(i64, String)> = written
            .iter()
            .map(|row| (row.created, row.object_id.clone()))
            .collect();
        assert_eq!(ours, rows);
    }
}

/// A row that stands out of the order of the commits sends the walk of one or two scopes' rows through the commit
/// index, which lists every candidate still, whether the row was moved behind the open of the store or ahead of it: a
/// decision of scope `scope-a` moved back to the third commit from the middle of the scope's rows, read at the tip
/// and at two snapshots behind its commit, and from the scope's newest row, read at a snapshot older than the commit
/// it was written in. Of two scopes, the row in the middle is moved and read at the tip and at an older snapshot, and
/// then the newest row of the second, `scope-a2`, read at such an older snapshot, where the row stands past the walk's
/// first row. Each walk hands its test the payload of each decision once: one that tests what the scopes' rows give it
/// before it turns to the commit index hands those twice.
#[test]
fn a_row_out_of_commit_order_sends_the_walk_through_the_commit_index() {
    let middle = (6, 3, "scope-a");
    let newest = (COMMITS - 1, COMMIT_ROWS - 1, "scope-a");
    let newest_of_the_second = (COMMITS - 1, 0, "scope-a2");
    for (alphas, (commit, row, scope), at) in [
        (1, middle, None),
        (1, middle, Some(8)),
        (1, newest, Some(5)),
        (2, middle, None),
        (2, newest_of_the_second, Some(5)),
        (1, middle, Some(5)),
        (2, middle, Some(5)),
    ] {
        let root = tempfile::tempdir().unwrap();
        let (store, mut written) = store(root.path(), alphas);
        let older = written[2 * COMMIT_ROWS].created;
        let moved = &mut written[commit * COMMIT_ROWS + row];
        assert!(moved.scope == Some(scope) && moved.needle);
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
        let listed = expected(&written, as_of);
        assert!(listed.contains(&(older, moved_id)));
        let lists_every_candidate = |store: &KernelStore| {
            let (found, handed) = walk(store, as_of, None, None, usize::MAX).unwrap();
            assert!(!found.by_scope, "{alphas}: {commit}/{row} at {as_of}");
            assert_eq!((ids(&found), found.cut), (listed.clone(), None));
            assert_eq!(handed_once(&handed), tested_at(&written, as_of));
        };
        lists_every_candidate(&store);
        drop(store);
        lists_every_candidate(&KernelStore::open(root.path()).unwrap());
    }
}

/// The count of the payloads that a walk handed its test, each of which names its decision and is handed once.
fn handed_once(handed: &[String]) -> usize {
    let decisions: BTreeSet<&String> = handed.iter().collect();
    assert_eq!(decisions.len(), handed.len(), "a payload was handed twice");
    handed.len()
}

/// Puts the decision `object_id` out of the order of the commits, in a store that stands in it: over the place of every
/// other row but the newest of its own scope, where `ahead`, or under the place of every row. Each row's rowid is
/// first taken ten times, which leaves room between two and their order as it was.
fn put_out_of_order(root: &std::path::Path, object_id: &str, ahead: bool) {
    let place = match ahead {
        true => "(SELECT MAX(d.rowid)-5 FROM decisions d WHERE d.scope_id=decisions.scope_id)",
        false => "-1",
    };
    let connection = connection(root);
    let spread = "UPDATE decisions SET rowid=-10*rowid; UPDATE decisions SET rowid=-rowid;";
    connection.execute_batch(spread).unwrap();
    let put = format!("UPDATE decisions SET rowid={place} WHERE object_id=?1");
    assert_eq!(connection.execute(&put, [object_id]), Ok(1));
}

/// The candidates of the walks of `store` at its tip that go on behind each cut, each of at most `most` decisions,
/// for a test that keeps the payloads that hold `words`, and whether each of the walks went by the scopes' rows.
fn listed_over_pages(store: &KernelStore, most: usize, words: &str) -> (Vec<String>, bool) {
    let everyone = ProjectScope::new(ALPHA_DIGEST).unwrap();
    let (tip, budget) = (store.tip().unwrap(), EvalBudget::unbounded());
    let (lists, mut listed, mut by_scope) = (ScopeListSlot::default(), Vec::new(), true);
    let mut keeps = |_: &str, payload: &[u8]| std::str::from_utf8(payload).unwrap().contains(words);
    let mut after = None;
    loop {
        let position = after.map(|created_commit_seq| ServingPosition {
            created_commit_seq,
            object_id: "",
        });
        let bounds = WalkBounds {
            decisions: most,
            ..UNBOUNDED
        };
        let found = store
            .matching_decisions_within_budget(
                tip, position, ALPHA, &everyone, None, &lists, bounds, &mut keeps, &budget,
            )
            .unwrap();
        listed.extend(ids(&found).into_iter().map(|(_, id)| id));
        by_scope &= found.by_scope;
        match found.cut {
            Some(cut) => after = Some(cut),
            None => return (listed, by_scope),
        }
    }
}

/// A store that holds one decision out of the order of the commits, the only one that a search matches, lists it over
/// pages of any bound, for a reader of one scope and for one of two, whichever of the two it stands under: a decision
/// of an old commit that stands over the rows of every newer one but the newest of its scope, and one of the newest
/// commit but one that stands under the rows of every older one. It does so where another program put the row there
/// while the store is open, also for pages read while the store's writer is out, in a commit that began behind the
/// other program's write, and behind the next open. A walk by the scopes' rows loses the decision behind a page's
/// bound, with no cut that tells it: the first stands past the later page's first row, and the later page is the
/// first to come to the second, whose commit the page before it has passed.
#[test]
fn a_store_with_one_row_out_of_order_lists_it_over_pages_of_any_bound() {
    for (alphas, scope) in [(1, "scope-a"), (2, "scope-a"), (2, "scope-a2")] {
        for ahead in [true, false] {
            let root = tempfile::tempdir().unwrap();
            let (store, written) = store(root.path(), alphas);
            let commit = if ahead { 1 } else { COMMITS - 2 };
            let moved = written[commit * COMMIT_ROWS..]
                .iter()
                .find(|row| row.scope == Some(scope))
                .unwrap();
            let lists_it = |store: &KernelStore, when: &str| {
                for most in [1, 4, 8, 9, usize::MAX] {
                    let (listed, _) = listed_over_pages(store, most, &moved.object_id);
                    let what = format!("{scope} of {alphas}, ahead: {ahead}, {when}, {most}");
                    assert_eq!(listed, std::slice::from_ref(&moved.object_id), "{what}");
                }
            };
            put_out_of_order(root.path(), &moved.object_id, ahead);
            lists_it(&store, "put behind the open");
            let inside = store.commit(intent("writer-out"), |_| {
                lists_it(&store, "inside a commit");
                Ok(String::new())
            });
            inside.unwrap();
            drop(store);
            lists_it(&KernelStore::open(root.path()).unwrap(), "opened again");
        }
    }
}

/// The rows of a commit of another project that stand out of the order move none of a reader's, whose own stand in it:
/// the newest commit at or before the snapshot is of `beta` alone, and its rows are put under every other row, or over
/// every other, where a walk that begins behind them lists none of the reader's rows, or those of newer commits too.
#[test]
fn a_commit_of_another_project_out_of_order_leaves_each_candidate_listed() {
    for alphas in 1..=2 {
        for (beta, place) in [(COMMITS, "-rowid"), (4, "rowid+1000")] {
            let root = tempfile::tempdir().unwrap();
            let (store, written) = store(root.path(), alphas);
            commit_beta(&store, COMMITS);
            let of_beta = format!("object_id LIKE 'beta-{beta:02}-%'");
            let connection = connection(root.path());
            let created = format!("SELECT MAX(created_commit_seq) FROM decisions WHERE {of_beta}");
            let as_of: i64 = connection
                .query_row(&created, [], |row| row.get(0))
                .unwrap();
            let put = format!("UPDATE decisions SET rowid={place} WHERE {of_beta}");
            assert_eq!(connection.execute(&put, []), Ok(3));
            let (found, _) = walk(&store, as_of, None, None, usize::MAX).unwrap();
            assert_eq!(ids(&found), expected(&written, as_of), "{alphas}, {beta}");
        }
    }
}

/// Commits one decision of `scope-a` that holds the needle under each of `names`, and adds it to `written`.
fn commit_more(store: &KernelStore, written: &mut Vec<Row>, names: &[&str]) {
    for name in names {
        commit_under(store, name, &["scope-a".to_string()]);
        written.push(Row {
            created: store.tip().unwrap(),
            retired: None,
            object_id: format!("object-{name}-scope-a"),
            scope: Some("scope-a"),
            needle: true,
        });
    }
}

/// A store is walked by the scopes' rows where they stand in the order of their commits: one that the kernel alone
/// wrote, behind an open and behind what it writes from there on, and one whose rows another program spread over more
/// rowids in their order, behind that write and behind the next open.
#[test]
fn a_store_whose_rows_stand_in_order_is_walked_by_its_scopes_rows() {
    for alphas in 1..=2 {
        let root = tempfile::tempdir().unwrap();
        let (store, mut written) = store(root.path(), alphas);
        drop(store);
        let in_order = |store: &KernelStore, written: &[Row]| {
            let listed = expected(written, i64::MAX).into_iter().map(|(_, id)| id);
            assert_eq!(
                listed_over_pages(store, 4, "needle"),
                (listed.collect(), true)
            );
        };
        let store = KernelStore::open(root.path()).unwrap();
        in_order(&store, &written);
        commit_more(&store, &mut written, &["later"]);
        in_order(&store, &written);
        let spread = "UPDATE decisions SET rowid=-10*rowid; UPDATE decisions SET rowid=-rowid;";
        connection(root.path()).execute_batch(spread).unwrap();
        in_order(&store, &written);
        drop(store);
        in_order(&KernelStore::open(root.path()).unwrap(), &written);
    }
}

/// A store whose rows stand in the order of their commits as it is opened, and whose next row or the one behind it does
/// not, lists every candidate over pages of one commit each behind two commits of the kernel: one whose last row has
/// the greatest rowid, under which the engine gives the next row one at random; one whose last row has the rowid before
/// the greatest, which the row of the first commit then takes; and one that holds a row of the commit behind the next,
/// as no log names it yet. A look that finds such a store in order vouches for rows that are not.
#[test]
fn a_store_whose_later_rows_stand_out_of_order_lists_them_over_pages() {
    for alphas in 1..=2 {
        for last_rowid in [Some(i64::MAX), Some(i64::MAX - 1), None] {
            let root = tempfile::tempdir().unwrap();
            let (store, mut written) = store(root.path(), alphas);
            commit_more(&store, &mut written, &["last"]);
            let ahead = store.tip().unwrap() + 2;
            drop(store);
            let change = if let Some(rowid) = last_rowid {
                format!("rowid={rowid}")
            } else {
                written.last_mut().unwrap().created = ahead;
                format!("created_commit_seq={ahead}")
            };
            let connection = connection(root.path());
            (connection.pragma_update(None, "foreign_keys", "OFF")).unwrap();
            let change =
                format!("UPDATE decisions SET {change} WHERE object_id='object-last-scope-a'");
            assert_eq!(connection.execute(&change, []), Ok(1));
            drop(connection);
            let store = KernelStore::open(root.path()).unwrap();
            commit_more(&store, &mut written, &["one", "two"]);
            let listed = expected(&written, store.tip().unwrap());
            let listed: Vec<String> = listed.into_iter().map(|(_, id)| id).collect();
            assert_eq!(listed.len(), 38);
            assert_eq!(listed_over_pages(&store, 1, "needle").0, listed, "{change}");
        }
    }
}

/// A decision row invalidated after the snapshot is a candidate of the walk at the snapshot, and of no walk at or
/// behind its invalidation, under one scope, under two and under three; nor of a walk at its invalidation that goes on behind
/// a position newer than the row, which a wrong walk that judges the invalidation at its position lists.
#[test]
fn a_decision_invalidated_after_the_snapshot_is_a_candidate_at_the_snapshot_alone() {
    for alphas in 1..=3 {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), alphas);
        let tip = store.tip().unwrap();
        let middle = written[5 * COMMIT_ROWS].created;
        let retired = written[2 * COMMIT_ROWS..3 * COMMIT_ROWS]
            .iter()
            .find(|row| row.needle && of_alpha(row.scope))
            .unwrap();
        let changed = connection(root.path())
            .execute(
                "UPDATE decisions SET invalidated_commit_seq=?1 WHERE object_id=?2",
                rusqlite::params![tip, retired.object_id],
            )
            .unwrap();
        assert_eq!(changed, 1);
        let position = (retired.created, retired.object_id.clone());
        let at_middle = ids(&walk(&store, middle, None, None, usize::MAX).unwrap().0);
        assert_eq!(at_middle, expected(&written, middle));
        assert!(at_middle.contains(&position));
        let mut at_tip = expected(&written, tip);
        at_tip.retain(|listed| *listed != position);
        assert_eq!(
            ids(&walk(&store, tip, None, None, usize::MAX).unwrap().0),
            at_tip
        );
        assert!(retired.created < middle);
        at_tip.retain(|listed| listed.0 <= middle);
        let behind = walk(&store, tip, Some((middle, "")), None, usize::MAX).unwrap();
        assert_eq!(behind.0.by_scope, alphas < 3);
        assert_eq!(ids(&behind.0), at_tip, "behind a position");
    }
}

/// A store of `alpha`'s scopes `scope-a-0` and on, `count` of them, and `beta`'s `scope-b`, with one decision of
/// each scope in one commit, each holding the needle and naming its scope in its rationale.
fn store_of_scopes(root: &std::path::Path, count: usize) -> KernelStore {
    let store = KernelStore::open(root).unwrap();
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
            for index in 0..count {
                envelope.insert_scope(project_scope(&format!("scope-a-{index}"), ALPHA_DIGEST))?;
            }
            envelope.insert_scope(project_scope("scope-b", BETA_DIGEST))?;
            Ok(String::new())
        })
        .unwrap();
    let scopes: Vec<String> = (0..count)
        .map(|index| format!("scope-a-{index}"))
        .chain(["scope-b".to_string()])
        .collect();
    commit_under(&store, "rows", &scopes);
    store
}

/// Commits one admitted decision under each of `scopes`, holding the needle and naming its scope in its rationale.
fn commit_under(store: &KernelStore, key: &str, scopes: &[String]) {
    store
        .commit(intent(key), |envelope| {
            for scope in scopes {
                let object = format!("object-{key}-{scope}");
                envelope.insert_decision(DecisionSpec {
                    decision_id: format!("decision-{object}"),
                    object_id: object.clone(),
                    domain_id: "domain".to_string(),
                    proposition_id: None,
                    scope_id: Some(scope.clone()),
                    anchor_id: None,
                    evidence_id: None,
                    decision_kind: "architecture".to_string(),
                    payload: DecisionPayload {
                        summary: "the needle".to_string(),
                        rationale: format!("under {scope}"),
                    },
                    source_kind: "fixture".to_string(),
                    source_id: object.clone(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                })?;
                envelope.record_admission(judged(&object, EventKind::Other, None))?;
            }
            Ok(String::new())
        })
        .unwrap();
}

/// Where more scopes can match the term than the scope terms' statement lists (512), the walk judges each scope
/// it meets by that statement and by its terms: it lists the decision of each of `alpha`'s 513 scopes and tests
/// no decision of `beta`'s.
#[test]
fn a_walk_past_the_listed_scopes_judges_each_scope_it_meets() {
    let root = tempfile::tempdir().unwrap();
    let store = store_of_scopes(root.path(), 513);
    let tip = store.tip().unwrap();
    let (found, handed) = walk(&store, tip, None, None, usize::MAX).unwrap();
    assert!(!found.by_scope);
    let mut all: Vec<(i64, String)> = (0..513)
        .map(|index| (tip, format!("object-rows-scope-a-{index}")))
        .collect();
    all.sort();
    assert_eq!(ids(&found), all);
    assert_eq!(handed.len(), 513);
    assert!(handed.iter().all(|payload| !payload.contains("scope-b")));
}

/// A walk asks its budget before each decision it tests. Over three decisions of `alpha` under three scopes, which
/// the walk reads by the commits, a test that cancels the
/// budget where it is handed the first payload is handed no second one, and the walk answers the deadline's error;
/// under a budget that nothing cancels, the same walk hands its test all three payloads.
#[test]
fn a_walk_whose_budget_is_cancelled_reads_no_further_payload() {
    let root = tempfile::tempdir().unwrap();
    let store = store_of_scopes(root.path(), 3);
    let tip = store.tip().unwrap();
    for cancels in [false, true] {
        let budget = EvalBudget::unbounded();
        let mut handed = 0;
        let mut keeps = |_: &str, _: &[u8]| {
            handed += 1;
            if cancels {
                budget.cancel();
            }
            false
        };
        let found = store.matching_decisions_within_budget(
            tip,
            None,
            ALPHA,
            &ProjectScope::new(ALPHA_DIGEST).unwrap(),
            None,
            &ScopeListSlot::default(),
            UNBOUNDED,
            &mut keeps,
            &budget,
        );
        if cancels {
            assert_eq!(found.err(), Some(kernel::KernelError::Deadline));
            assert_eq!(handed, 1);
        } else {
            assert_eq!(found.map(|found| found.candidates), Ok(Vec::new()));
            assert_eq!(handed, 3);
        }
    }
}

/// A scope the scope terms' statement keeps for the term, but whose terms do not name the project, as a range on
/// the project does, has no decision tested. Where its terms do not load, a walk that meets one of its decisions
/// fails, whatever that decision's text holds, and a walk that meets none is served.
#[test]
fn a_kept_scope_is_judged_by_its_terms_before_its_decisions_are_tested() {
    let root = tempfile::tempdir().unwrap();
    let (store, written) = store(root.path(), 1);
    let older = written[0].created;
    store
        .commit(intent("range"), |envelope| {
            envelope.insert_scope(ScopeSpec {
                terms: vec![ScopeTermSpec {
                    dimension: "project".to_string(),
                    operator: "range".to_string(),
                    range_start: Some(format!("{ALPHA_DIGEST}~")),
                    ..ScopeTermSpec::default()
                }],
                ..project_scope("scope-range", ALPHA_DIGEST)
            })?;
            Ok(String::new())
        })
        .unwrap();
    commit_under(&store, "range-rows", &["scope-range".to_string()]);
    let tip = store.tip().unwrap();
    let (found, handed) = walk(&store, tip, None, None, usize::MAX).unwrap();
    assert!(found.by_scope, "one of the two kept scopes names it");
    assert_eq!(ids(&found), expected(&written, tip));
    assert!(
        handed
            .iter()
            .all(|payload| !payload.contains("scope-range"))
    );
    connection(root.path())
        .execute(
            "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,set_values)
             VALUES('scope-range',(SELECT MAX(ordinal)+1 FROM scope_term WHERE scope_id='scope-range'),
                    'branch','set',CAST('not json' AS BLOB))",
            [],
        )
        .unwrap();
    assert!(matches!(
        walk(&store, tip, None, None, usize::MAX),
        Err(kernel::KernelError::CorruptCanonicalRow)
    ));
    let behind = walk(&store, tip, Some((older, "")), None, usize::MAX)
        .unwrap()
        .0;
    assert_eq!(ids(&behind), expected(&written, older));
}

/// A scope that one principal alone reads takes no other reader's walk off the project's own scope, and its principal
/// reads two scopes, the project's and her own, by their rows. Each of the three readers is served under a budget of
/// the rows of the scopes it reads and one more for each of those scopes, for the row at which the scope is judged,
/// which the walk steps to again; a walk by the commits steps to the rows of `beta` and to those under no scope as
/// well, and spends it. The budget does count: held to one row less than she steps to, her walk ends as at a
/// deadline.
#[test]
fn a_principals_scope_leaves_each_readers_walk_to_the_rows_of_its_own_scopes() {
    let root = tempfile::tempdir().unwrap();
    let (store, written) = store(root.path(), 1);
    insert_principals(&store, &["hers".to_string()]);
    commit_under(&store, "her-rows", &["scope-hers".to_string()]);
    let tip = store.tip().unwrap();
    let everyone = ProjectScope::new(ALPHA_DIGEST).unwrap();
    let [his, hers] =
        ["his", "hers"].map(|name| everyone.clone().with_entity(&format!("principal:{name}")));
    for (reader, own) in [(&everyone, 0), (&his, 0), (&hers, 1)] {
        let rows = tested_at(&written, tip) + own;
        store.set_matching_walk_rows_for_test(rows + 1 + own);
        let (form, candidates) = walk_of(&store, reader);
        assert_eq!((form, candidates.len()), (true, rows));
    }
    store.set_matching_walk_rows_for_test(tested_at(&written, tip) + 2);
    let short = walk_by(&store, &hers, tip, None, None, UNBOUNDED);
    assert_eq!(short.err(), Some(kernel::KernelError::Deadline));
}

/// Lays the scope `scope-<name>` of the rows of `alpha` that `principal:<name>` alone reads, for each of `names`, once
/// for a store.
fn insert_principals(store: &KernelStore, names: &[String]) {
    let laid = store.commit(intent("principals"), |envelope| {
        for name in names {
            let mut scope = project_scope(&format!("scope-{name}"), ALPHA_DIGEST);
            let mut entity = scope.terms[0].clone();
            entity.dimension = "entity".to_string();
            entity.exact_value = Some(format!("principal:{name}"));
            scope.terms.push(entity);
            envelope.insert_scope(scope)?;
        }
        Ok(String::new())
    });
    assert!(
        !laid.unwrap().replayed,
        "the principals of a store are laid once"
    );
}

/// A walk reads the rows of its reader's scopes beside any number of the project's principals, also where more scopes
/// can match than a list keeps, which is 512: the walk then judges the scopes that no exact `entity` term settles for
/// another reader. A reader with no scope of its own reads the shared scope's rows, and no row where there is none,
/// of one principal's scope as of many. The first principal reads her own row and the shared one. Each walk is
/// served under a budget of the rows it reads and one more for each scope it is walked by, which a walk by the
/// commits spends, and its candidates are no other principal's.
///
/// Then a term of the second principal's scope is damaged, one that no listing reads, and the first principal is served
/// her two rows as before, in a list and past it. A walk that loads each scope whole to judge it fails there where a
/// list keeps the scopes.
#[test]
fn a_walk_reads_the_rows_of_its_readers_scopes_beside_any_number_of_principals() {
    for (shared, principals) in [(1, 511), (1, 512), (0, 512), (0, 1), (0, 2)] {
        let root = tempfile::tempdir().unwrap();
        let store = store_of_scopes(root.path(), shared);
        let names: Vec<String> = (0..principals).map(|index| format!("p-{index}")).collect();
        insert_principals(&store, &names);
        let scopes: Vec<String> = names.iter().map(|name| format!("scope-{name}")).collect();
        commit_under(&store, "own", &scopes);
        let expected: Vec<String> = (0..shared)
            .map(|index| format!("object-rows-scope-a-{index}"))
            .collect();
        let everyone = ProjectScope::new(ALPHA_DIGEST).unwrap();
        let [nobody, first] = ["nobody", "p-0"]
            .map(|name| everyone.clone().with_entity(&format!("principal:{name}")));
        let what = format!("{shared} shared, {principals} principals");
        store.set_matching_walk_rows_for_test(2 * shared);
        for reader in [everyone, nobody] {
            assert_eq!(walk_of(&store, &reader), (true, expected.clone()), "{what}");
        }
        store.set_matching_walk_rows_for_test(2 * shared + 2);
        let mut hers = vec!["object-own-scope-p-0".to_string()];
        hers.extend(expected);
        assert_eq!(walk_of(&store, &first), (true, hers.clone()), "{what}");
        if principals > 1 {
            let damage = "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,set_values)
                 VALUES('scope-p-1',(SELECT MAX(ordinal)+1 FROM scope_term WHERE scope_id='scope-p-1'),
                        'branch','set',CAST('not json' AS BLOB))";
            assert_eq!(connection(root.path()).execute(damage, []), Ok(1));
            assert_eq!(
                walk_of(&store, &first),
                (true, hers),
                "{what}, behind the damage"
            );
        }
    }
}

/// A walk reads the rows of its reader's scopes alone beside any number of scopes that may name the project and that
/// nothing but their judge rules out: 600 principals of names beyond ASCII, whose `entity` terms settle nothing in the
/// listing. A principal is served her own row and the shared one, and a reader with none the shared one, each under a
/// budget of those rows and one more for each scope, where a walk by the commits steps to each principal's row.
#[test]
fn a_walk_reads_the_rows_of_its_readers_scopes_beside_any_number_that_the_judge_alone_rules_out() {
    let root = tempfile::tempdir().unwrap();
    let store = store_of_scopes(root.path(), 1);
    let names: Vec<String> = (0..600).map(|index| format!("é-{index}")).collect();
    insert_principals(&store, &names);
    let scopes: Vec<String> = names.iter().map(|name| format!("scope-{name}")).collect();
    commit_under(&store, "own", &scopes);
    let everyone = ProjectScope::new(ALPHA_DIGEST).unwrap();
    let hers = everyone.clone().with_entity("principal:é-7");
    let [own, shared] = ["object-own-scope-é-7", "object-rows-scope-a-0"].map(str::to_string);
    store.set_matching_walk_rows_for_test(2);
    assert_eq!(walk_of(&store, &everyone), (true, vec![shared.clone()]));
    store.set_matching_walk_rows_for_test(4);
    assert_eq!(walk_of(&store, &hers), (true, vec![own, shared]));
}

/// The order of the rows is looked up anew for a store that a restore installs: a store that holds a row out of the
/// order of the commits, restored over one that holds none, is walked by the commits and lists that row over pages
/// of one commit each, and the store that stands in the order, restored over it in turn, is walked by its scopes'
/// rows again.
#[test]
fn a_restored_store_is_walked_by_the_order_of_its_own_rows() {
    let [root, other_root, copies] = std::array::from_fn(|_| tempfile::tempdir().unwrap());
    let private = std::os::unix::fs::PermissionsExt::from_mode(0o700);
    std::fs::set_permissions(copies.path(), private).unwrap();
    let copy = |store: &KernelStore| {
        let request = kernel::BackupRequest {
            destination_directory: copies.path().to_path_buf(),
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(30),
            capture_pin_expires_at: None,
        };
        store.backup(request).unwrap().destination_path
    };
    drop(store(other_root.path(), 2));
    let (store, written) = store(root.path(), 2);
    let in_order = copy(&store);
    let moved = (written[COMMIT_ROWS..].iter())
        .find(|row| row.scope == Some("scope-a2"))
        .unwrap();
    put_out_of_order(other_root.path(), &moved.object_id, true);
    let out_of_order = copy(&KernelStore::open(other_root.path()).unwrap());

    let only = vec![moved.object_id.clone()];
    store.restore(&out_of_order).unwrap();
    assert_eq!(
        listed_over_pages(&store, 4, &moved.object_id),
        (only.clone(), false)
    );
    store.restore(&in_order).unwrap();
    assert_eq!(listed_over_pages(&store, 4, &moved.object_id), (only, true));
}

/// A store of one shared scope of `alpha` and `principals` principals, `p-0` and on, with one decision under each
/// scope, and the first principal as a reader.
fn store_of_principals(root: &std::path::Path, principals: usize) -> (KernelStore, ProjectScope) {
    let store = store_of_scopes(root, 1);
    let names: Vec<String> = (0..principals).map(|index| format!("p-{index}")).collect();
    insert_principals(&store, &names);
    let scopes: Vec<String> = names.iter().map(|name| format!("scope-{name}")).collect();
    commit_under(&store, "own", &scopes);
    let first = ProjectScope::new(ALPHA_DIGEST).unwrap();
    (store, first.with_entity("principal:p-0"))
}

/// A reader's own scope whose `entity` value no longer reads as text fails the walk that meets its decision, in a
/// project of 512 scopes and in one of 513, where the walk keeps no list of them: it leaves a scope out unjudged
/// only where its `entity` value reads as another reader's. Ahead of the damage she is served her own row and the
/// shared one. A wrong walk that takes every value but her own for another reader's leaves her scope out at 513
/// scopes, and is served the shared row alone, with no sign that her record is missing.
#[test]
fn a_readers_own_scope_whose_entity_value_does_not_read_fails_her_walk_at_any_number_of_scopes() {
    for principals in [511, 512] {
        let root = tempfile::tempdir().unwrap();
        let (store, first) = store_of_principals(root.path(), principals);
        let own = ["object-own-scope-p-0", "object-rows-scope-a-0"].map(str::to_string);
        assert_eq!(
            walk_of(&store, &first),
            (true, own.to_vec()),
            "{principals}"
        );
        let damage = "UPDATE scope_term SET exact_value=CAST(x'ff' AS TEXT)||exact_value
             WHERE scope_id='scope-p-0' AND dimension='entity'";
        assert_eq!(connection(root.path()).execute(damage, []), Ok(1));
        let tip = store.tip().unwrap();
        let served = walk_by(&store, &first, tip, None, None, UNBOUNDED);
        let failed = served.map(|(found, _)| ids(&found)).err();
        assert_eq!(failed, Some(kernel::KernelError::Io), "{principals}");
    }
}

/// Where more scopes can match than a list keeps, a scope whose project term is a set that does not parse can be the
/// reader's: with the first principal's own scope and the shared one it is the third, and her walk is made by the
/// commit index. While it holds no decision, the walk meets none of it and she is served her own row and the shared
/// one. So she is where another principal's scope, which does hold one, has such a project term as well: its `entity`
/// term settles it, and the walk by the commits leaves it out as the look ahead of it did. A wrong walk by the commits
/// that loads each scope it meets whole fails there. Once the first of the two scopes holds a decision, the walk
/// meets it and fails, since neither its terms nor its id say whose it is.
#[test]
fn a_set_that_does_not_parse_sends_a_walk_past_the_list_to_the_commit_index() {
    let root = tempfile::tempdir().unwrap();
    let (store, first) = store_of_principals(root.path(), 512);
    let laid = store.commit(intent("unparsed"), |envelope| {
        envelope.insert_scope(project_scope("scope-unparsed", BETA_DIGEST))?;
        let mut of_another = project_scope("scope-of-another", ALPHA_DIGEST);
        of_another.terms.push(ScopeTermSpec {
            dimension: "entity".to_string(),
            operator: "exact".to_string(),
            exact_value: Some("principal:another".to_string()),
            ..ScopeTermSpec::default()
        });
        envelope.insert_scope(of_another)?;
        Ok(String::new())
    });
    laid.unwrap();
    commit_under(&store, "theirs", &["scope-of-another".to_string()]);
    let damage =
        "UPDATE scope_term SET operator='set',exact_value=NULL,set_values=CAST('not json' AS BLOB)
         WHERE scope_id='scope-unparsed'";
    let connection = connection(root.path());
    assert_eq!(connection.execute(damage, []), Ok(1));
    let own = ["object-own-scope-p-0", "object-rows-scope-a-0"].map(str::to_string);
    assert_eq!(walk_of(&store, &first), (false, own.to_vec()));
    let of_another =
        "UPDATE scope_term SET operator='set',exact_value=NULL,set_values=CAST('not json' AS BLOB)
         WHERE scope_id='scope-of-another' AND dimension='project'";
    assert_eq!(connection.execute(of_another, []), Ok(1));
    assert_eq!(walk_of(&store, &first), (false, own.to_vec()));
    let mend = "UPDATE scope_term SET operator='exact',exact_value=?1,set_values=NULL
                WHERE scope_id='scope-unparsed'";
    assert_eq!(connection.execute(mend, [BETA_DIGEST]), Ok(1));
    commit_under(&store, "met", &["scope-unparsed".to_string()]);
    assert_eq!(connection.execute(damage, []), Ok(1));
    let met = walk_by(&store, &first, store.tip().unwrap(), None, None, UNBOUNDED);
    assert_eq!(
        met.map(|(found, _)| ids(&found)).err(),
        Some(kernel::KernelError::CorruptCanonicalRow)
    );
}

/// A redacted value can be any, and keeps its scope for the judge alike where a list keeps the scopes that can match,
/// 512 here, and where they are two more. Under a term whose own value is redacted, which the other project's one scope
/// can match as well, the first principal is served her own row and the shared one, as under her project's digest. So
/// she is where the other project's value is redacted and its scope does not load, since a redacted value is no
/// reader's for certain. A wrong look past the list that asks for the term's value alone serves her nothing under the
/// redacted term, and a judge that loads that scope whole fails her.
#[test]
fn a_redacted_value_keeps_its_scope_in_a_list_and_past_it() {
    for principals in [510, 512] {
        let root = tempfile::tempdir().unwrap();
        let (store, first) = store_of_principals(root.path(), principals);
        let served = |value: &str| {
            let (lists, budget) = (ScopeListSlot::default(), EvalBudget::unbounded());
            let keeps = &mut |_: &str, _: &[u8]| true;
            let term = ScopeTermFilter { value, ..ALPHA };
            let tip = store.tip().unwrap();
            let found = store.matching_decisions_within_budget(
                tip, None, term, &first, None, &lists, UNBOUNDED, keeps, &budget,
            );
            found.map(|found| ids(&found).into_iter().map(|(_, id)| id).collect())
        };
        let own = ["object-own-scope-p-0", "object-rows-scope-a-0"].map(str::to_string);
        for value in [ALPHA_DIGEST, "<REDACTED:project>"] {
            assert_eq!(served(value), Ok(own.to_vec()), "{principals}, {value}");
        }
        let damage =
            "UPDATE scope_term SET exact_value='<REDACTED:project>' WHERE scope_id='scope-b';
                      INSERT INTO scope_term(scope_id,ordinal,dimension,operator,set_values)
                      VALUES('scope-b',1,'branch','set',CAST('not json' AS BLOB))";
        connection(root.path()).execute_batch(damage).unwrap();
        assert_eq!(served(ALPHA_DIGEST), Ok(own.to_vec()), "{principals}");
    }
}

/// A scope whose id is not UTF-8 names no scope that a walk reads, and leaves a list of few scopes the list of the
/// others. Two shared scopes of the project hold a decision each, and the id of one is damaged: the first principal is
/// served her own row and that of the other shared scope. So she is once a term of the second principal's scope is
/// damaged too. A wrong walk that fails on the one id, or on the other reader's term, serves her nothing.
#[test]
fn a_scope_id_that_is_not_utf8_leaves_a_short_list_of_the_others() {
    let root = tempfile::tempdir().unwrap();
    let store = store_of_scopes(root.path(), 2);
    insert_principals(&store, &["p-0", "p-1"].map(str::to_string));
    let own = ["scope-p-0", "scope-p-1"].map(str::to_string);
    commit_under(&store, "own", &own);
    let connection = connection(root.path());
    (connection.pragma_update(None, "foreign_keys", "OFF")).unwrap();
    for table in ["scopes", "scope_term", "decisions"] {
        let damage = format!(
            "UPDATE {table} SET scope_id=CAST(x'ff' AS TEXT)||scope_id WHERE scope_id='scope-a-1'"
        );
        assert_eq!(connection.execute(&damage, []), Ok(1), "{table}");
    }
    let first = ProjectScope::new(ALPHA_DIGEST).unwrap();
    let first = first.with_entity("principal:p-0");
    let own = ["object-own-scope-p-0", "object-rows-scope-a-0"].map(str::to_string);
    assert_eq!(walk_of(&store, &first), (true, own.to_vec()));
    let damage = "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,set_values)
                  VALUES('scope-p-1',2,'branch','set',CAST('not json' AS BLOB))";
    assert_eq!(connection.execute(damage, []), Ok(1));
    assert_eq!(walk_of(&store, &first), (true, own.to_vec()));
}

/// The form of `reader`'s walk of every payload at the tip, and the ids of its candidates.
fn walk_of(store: &KernelStore, reader: &ProjectScope) -> (bool, Vec<String>) {
    let (lists, budget) = (ScopeListSlot::default(), EvalBudget::unbounded());
    let keeps = &mut |_: &str, _: &[u8]| true;
    let tip = store.tip().unwrap();
    let found = store
        .matching_decisions_within_budget(
            tip, None, ALPHA, reader, None, &lists, UNBOUNDED, keeps, &budget,
        )
        .unwrap();
    let candidates = ids(&found).into_iter().map(|(_, id)| id).collect();
    (found.by_scope, candidates)
}

/// A principal whose only row is retired is served the shared row, under a budget of that row and the same row again,
/// behind the judge: the case holds what she is served and the rows stepped to, and not that her scope is listed.
/// Another reader, where two principals' rows were written and none is shared, is admitted to neither scope and is
/// served under a budget of no row, also where one principal's only row is retired and the other's stands. That
/// reader is served so at the snapshot ahead of the retirement as well, where both rows stand: a walk with no
/// admitted scope reads no decision at any snapshot.
#[test]
fn a_principals_retired_row_leaves_each_readers_walk_to_its_own_rows() {
    let everyone = ProjectScope::new(ALPHA_DIGEST).unwrap();
    let of = |name: &str| everyone.clone().with_entity(&format!("principal:{name}"));
    for (shared, names, retired, reader, listed) in [
        (
            1,
            &["alice"][..],
            &["alice"][..],
            of("alice"),
            &["object-rows-scope-a-0"][..],
        ),
        (0, &["alice", "bob"], &["alice", "bob"], of("carol"), &[]),
        (0, &["alice", "bob"], &["bob"], of("carol"), &[]),
    ] {
        let root = tempfile::tempdir().unwrap();
        let store = store_of_scopes(root.path(), shared);
        let names: Vec<String> = names.iter().map(|name| (*name).to_string()).collect();
        insert_principals(&store, &names);
        let scopes: Vec<String> = names.iter().map(|name| format!("scope-{name}")).collect();
        commit_under(&store, "own", &scopes);
        let retirement = store.commit(intent("retire"), |envelope| {
            for name in retired {
                envelope.retire_decision(&format!("object-own-scope-{name}"))?;
            }
            Ok(String::new())
        });
        retirement.unwrap();
        let listed = listed.iter().map(|id| (*id).to_string()).collect();
        store.set_matching_walk_rows_for_test(2 * shared);
        assert_eq!(
            walk_of(&store, &reader),
            (true, listed),
            "{names:?} {retired:?}"
        );
        if shared == 0 {
            let earlier = store.tip().unwrap() - 1;
            let (found, handed) = walk_by(&store, &reader, earlier, None, None, UNBOUNDED).unwrap();
            assert!(found.by_scope && ids(&found).is_empty() && handed.is_empty());
        }
    }
}

/// Where the one scope the statement keeps for the term does not name the project, the walk reads no row of it:
/// held to a budget of no row it is served, with no candidate, also where a decision of the scope has an object id
/// that is not UTF-8. A wrong walk that steps to the scope's first row to judge it spends that budget. Where the
/// scope's terms do not load, a walk that meets one of its decisions fails,
/// and a walk at a snapshot that holds none of them is served. So is a walk that goes on behind the scope's one
/// decision, which passes over it and judges no scope; a wrong walk that judges the scope before it passes over
/// the decision fails. A walk behind a position ahead of that decision in its commit meets it and fails.
#[test]
fn a_lone_kept_scope_of_another_project_has_no_decision_tested() {
    let root = tempfile::tempdir().unwrap();
    let store = store_of_scopes(root.path(), 0);
    let before_the_range = store.tip().unwrap();
    store
        .commit(intent("range"), |envelope| {
            envelope.insert_scope(ScopeSpec {
                terms: vec![ScopeTermSpec {
                    dimension: "project".to_string(),
                    operator: "range".to_string(),
                    range_start: Some(format!("{ALPHA_DIGEST}~")),
                    ..ScopeTermSpec::default()
                }],
                ..project_scope("scope-range", ALPHA_DIGEST)
            })?;
            Ok(String::new())
        })
        .unwrap();
    commit_under(&store, "range-rows", &["scope-range".to_string()]);
    let tip = store.tip().unwrap();
    store.set_matching_walk_rows_for_test(0);
    let (found, handed) = walk(&store, tip, None, None, usize::MAX).unwrap();
    assert!(found.by_scope, "the statement keeps one scope");
    assert!(ids(&found).is_empty() && handed.is_empty(), "{handed:?}");
    let connection = connection(root.path());
    connection.execute_batch("PRAGMA foreign_keys=OFF").unwrap();
    for (to, from) in [
        ("CAST(x'ff61' AS TEXT)", "'object-range-rows-scope-range'"),
        ("'object-range-rows-scope-range'", "CAST(x'ff61' AS TEXT)"),
    ] {
        let rename = format!("UPDATE decisions SET object_id={to} WHERE object_id={from}");
        assert_eq!(connection.execute(&rename, []).unwrap(), 1);
        let (found, handed) = walk(&store, tip, None, None, usize::MAX).unwrap();
        assert!(found.by_scope && ids(&found).is_empty() && handed.is_empty());
    }
    store.set_matching_walk_rows_for_test(usize::MAX);
    connection
        .execute(
            "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,set_values)
             VALUES('scope-range',(SELECT MAX(ordinal)+1 FROM scope_term WHERE scope_id='scope-range'),
                    'branch','set',CAST('not json' AS BLOB))",
            [],
        )
        .unwrap();
    assert!(matches!(
        walk(&store, tip, None, None, usize::MAX),
        Err(kernel::KernelError::CorruptCanonicalRow)
    ));
    let earlier = walk(&store, before_the_range, None, None, usize::MAX)
        .unwrap()
        .0;
    assert!(ids(&earlier).is_empty());
    let passed = (tip, "object-range-rows-scope-range");
    let (behind, handed) = walk(&store, tip, Some(passed), None, usize::MAX).unwrap();
    assert!(behind.by_scope && ids(&behind).is_empty() && handed.is_empty());
    assert!(matches!(
        walk(&store, tip, Some((tip, "")), None, usize::MAX),
        Err(kernel::KernelError::CorruptCanonicalRow)
    ));
}

/// A walk by the commit index judges no scope the statement does not keep, and reads no id it passes over: a
/// `beta` scope whose terms do not load, a `beta` decision whose scope id is not UTF-8, and another whose object
/// id is not UTF-8, leave the walk's candidates as they are. The store holds three scopes of `alpha`, so the walk
/// reads the commits.
#[test]
fn a_walk_reads_nothing_of_the_decisions_it_passes_over() {
    let root = tempfile::tempdir().unwrap();
    let (store, written) = store(root.path(), 3);
    let tip = store.tip().unwrap();
    let connection = connection(root.path());
    connection.execute_batch("PRAGMA foreign_keys=OFF").unwrap();
    connection
        .execute(
            "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,set_values)
             VALUES('scope-b',(SELECT MAX(ordinal)+1 FROM scope_term WHERE scope_id='scope-b'),
                    'branch','set',CAST('not json' AS BLOB))",
            [],
        )
        .unwrap();
    let changed = connection
        .execute(
            "UPDATE decisions SET scope_id=CAST(x'ff62' AS TEXT) WHERE object_id='beta-01-0'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);
    let changed = connection
        .execute(
            "UPDATE decisions SET object_id=CAST(x'ff63' AS TEXT) WHERE object_id='beta-04-0'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);
    let (found, _) = walk(&store, tip, None, None, usize::MAX).unwrap();
    assert!(!found.by_scope);
    assert_eq!(ids(&found), expected(&written, tip));
}

/// A decision of an admitted scope whose object id is not UTF-8 fails the walk that meets it, whatever its text
/// holds, by the scopes' rows and by the commits, where a surface serves it; a walk at a snapshot older than its commit
/// is served. One that the store hides is passed over by either walk, which keeps what it keeps without the damage. A
/// wrong walk that passes over the served one serves the walk at the tip without it, and one that fails on the hidden
/// one tells that it is there.
#[test]
fn a_decision_whose_object_id_is_not_utf8_fails_the_walk_that_meets_it_where_a_surface_serves_it() {
    for (alphas, is_served) in (1..=3).flat_map(|alphas| [(alphas, false), (alphas, true)]) {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = store(root.path(), alphas);
        let damaged = written[2 * COMMIT_ROWS..3 * COMMIT_ROWS]
            .iter()
            .find(|row| !row.needle && of_alpha(row.scope))
            .unwrap();
        let tip = commit(&store, "judged", |envelope| {
            envelope.record_admission(judged(&damaged.object_id, EventKind::Other, None))?;
            if !is_served {
                let reject = judged(&damaged.object_id, EventKind::ExplicitReject, None);
                envelope.record_admission(reject)?;
            }
            Ok(())
        });
        let connection = connection(root.path());
        connection.execute_batch("PRAGMA foreign_keys=OFF").unwrap();
        let changed = connection
            .execute(
                "UPDATE decisions SET object_id=CAST(x'ff61' AS TEXT) WHERE object_id=?1",
                [&damaged.object_id],
            )
            .unwrap();
        assert_eq!(changed, 1);
        let met = walk(&store, tip, None, None, usize::MAX);
        if is_served {
            assert!(matches!(met, Err(kernel::KernelError::Io)));
        } else {
            assert_eq!(ids(&met.unwrap().0), expected(&written, tip));
        }
        let older = written[COMMIT_ROWS].created;
        let (found, _) = walk(&store, older, None, None, usize::MAX).unwrap();
        assert_eq!(found.by_scope, alphas < 3);
        assert_eq!(ids(&found), expected(&written, older));
    }
}

/// The decision `object` of `scope-a` with these two texts.
fn under_scope_a(object: &str, summary: &str, rationale: String) -> DecisionSpec {
    DecisionSpec {
        decision_id: format!("decision-{object}"),
        object_id: object.to_string(),
        domain_id: "domain".to_string(),
        proposition_id: None,
        scope_id: Some("scope-a".to_string()),
        anchor_id: None,
        evidence_id: None,
        decision_kind: "architecture".to_string(),
        payload: DecisionPayload {
            summary: summary.to_string(),
            rationale,
        },
        source_kind: "fixture".to_string(),
        source_id: object.to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    }
}

/// A walk of one scope's rows reads a short payload with its row and a longer one by its row, when it tests it.
/// Either way the test is handed each stored payload whole and once: here two of 100 KiB, one with the needle at
/// its end, with a short one between them in their commit. A wrong walk that tests a payload its listing did not
/// carry as an empty one, or passes over it, keeps no long candidate, and one that finds the short payload behind
/// the bytes of the long ones hands the test another text for it.
#[test]
fn a_payload_too_long_to_read_with_its_row_is_read_by_its_row_and_tested() {
    let root = tempfile::tempdir().unwrap();
    let (store, written) = store(root.path(), 1);
    store
        .commit(intent("long"), |envelope| {
            for (object, bytes, tail) in [
                ("long-with", 100 * 1024, "needle"),
                ("long-with-a-short-one", 10, "needle"),
                ("long-without", 100 * 1024, "nothing"),
            ] {
                let rationale = format!("{} {tail}", "x".repeat(bytes));
                envelope.insert_decision(under_scope_a(object, "a long line", rationale))?;
            }
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    let (found, handed) = walk(&store, tip, None, None, usize::MAX).unwrap();
    assert!(found.by_scope, "one scope is read by its own rows");
    let mut candidates = vec![
        (tip, "long-with".to_string()),
        (tip, "long-with-a-short-one".to_string()),
    ];
    candidates.extend(expected(&written, tip));
    assert_eq!(ids(&found), candidates);
    assert_eq!(handed.len(), tested_at(&written, tip) + 3);
    for (bytes, tail) in [
        (100 * 1024, "needle"),
        (10, "needle"),
        (100 * 1024, "nothing"),
    ] {
        let rationale = format!("{} {tail}", "x".repeat(bytes));
        let stored = format!("{{\"summary\":\"a long line\",\"rationale\":\"{rationale}\"}}");
        let times = handed.iter().filter(|payload| **payload == stored).count();
        assert_eq!(times, 1, "the payload of {bytes} bytes and {tail}");
    }
}

/// A walk of one scope's rows asks its budget before each decision it tests, those whose payloads its listing read
/// among them: a test that cancels the budget where it is handed the first payload of a commit of several is handed
/// no second one, and the walk answers the deadline's error. A wrong walk that asks only ahead of a payload it reads
/// by its row, or once for a commit, hands over more.
#[test]
fn a_walk_of_one_scopes_rows_whose_budget_is_cancelled_tests_no_further_decision() {
    let root = tempfile::tempdir().unwrap();
    let (store, written) = store(root.path(), 1);
    let tip = store.tip().unwrap();
    let (found, handed) = walk(&store, tip, None, None, usize::MAX).unwrap();
    assert!(found.by_scope && handed.len() == tested_at(&written, tip));
    let budget = EvalBudget::unbounded();
    let mut handed = 0;
    let found = store.matching_decisions_within_budget(
        tip,
        None,
        ALPHA,
        &ProjectScope::new(ALPHA_DIGEST).unwrap(),
        None,
        &ScopeListSlot::default(),
        UNBOUNDED,
        &mut |_, _| {
            handed += 1;
            budget.cancel();
            false
        },
        &budget,
    );
    assert_eq!(found.err(), Some(kernel::KernelError::Deadline));
    assert_eq!(handed, 1);
}

/// A walk of one scope's rows hands its test the payloads in serving order: the newer
/// commit first, and inside a commit the lower object id, whatever order the rows were written in. Three commits
/// of three decisions, each with a text of its own and written in the order `c`, `a`, `b`, are handed as `a`, `b`,
/// `c` of the newest commit, then of the one before. A wrong walk that tests a row where its listing meets it hands
/// them in the order of the rows.
#[test]
fn a_walk_of_one_scopes_rows_hands_its_test_the_payloads_in_serving_order() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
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
            envelope.insert_scope(project_scope("scope-a", ALPHA_DIGEST))?;
            Ok(String::new())
        })
        .unwrap();
    for commit in 0..3 {
        store
            .commit(intent(&format!("rows-{commit}")), |envelope| {
                for name in ["c", "a", "b"] {
                    let object = format!("{commit}-{name}");
                    let summary = format!("the needle of {object}");
                    envelope.insert_decision(under_scope_a(&object, &summary, String::new()))?;
                }
                Ok(String::new())
            })
            .unwrap();
    }
    let (found, handed) = walk(&store, store.tip().unwrap(), None, None, usize::MAX).unwrap();
    assert!(found.by_scope, "one scope is read by its own rows");
    let order = [
        "2-a", "2-b", "2-c", "1-a", "1-b", "1-c", "0-a", "0-b", "0-c",
    ];
    let named: Vec<String> = (order.iter())
        .map(|object| format!("{{\"summary\":\"the needle of {object}\",\"rationale\":\"\"}}"))
        .collect();
    assert_eq!(handed, named);
    let listed: Vec<String> = ids(&found).into_iter().map(|(_, object)| object).collect();
    assert_eq!(listed, order);
}

/// A walk of one scope's rows holds at most 32 MiB of one commit's payloads, those it read with their rows, and reads
/// the rest of that commit's by their rows when it tests them. Either way its test is handed each stored payload
/// whole and once: here a commit of 8,200 decisions whose payloads, each of 4,094 or 4,095 bytes and so read with its
/// row, come to more than 32 MiB together. A wrong walk that takes down a place in its buffer for a payload it did
/// not keep there finds no such place for the last of them, and one that does not ask the bound fails the walk's
/// assertion that it held no more.
#[test]
fn a_commit_of_more_short_payloads_than_a_walk_holds_is_tested_whole() {
    const DECISIONS: usize = 8_200;
    let root = tempfile::tempdir().unwrap();
    let (store, written) = store(root.path(), 1);
    let rationale = |index: usize| {
        let tail = if index.is_multiple_of(2) {
            "needle"
        } else {
            "nothing"
        };
        format!("{} {tail} {index:05}", "x".repeat(4_046))
    };
    store
        .commit(intent("many"), |envelope| {
            for index in 0..DECISIONS {
                let object = format!("many-{index:05}");
                envelope.insert_decision(under_scope_a(&object, "a line", rationale(index)))?;
            }
            Ok(String::new())
        })
        .unwrap();
    let stored: Vec<String> = (0..DECISIONS)
        .map(|index| {
            let rationale = rationale(index);
            format!("{{\"summary\":\"a line\",\"rationale\":\"{rationale}\"}}")
        })
        .collect();
    let longest = stored.iter().map(String::len).max();
    assert_eq!(longest, Some(4_095), "each payload is read with its row");
    let bytes: usize = stored.iter().map(String::len).sum();
    assert!(bytes > 32 * 1024 * 1024, "{bytes} bytes");
    let tip = store.tip().unwrap();
    let (found, handed) = walk(&store, tip, None, None, usize::MAX).unwrap();
    assert!(found.by_scope, "one scope is read by its own rows");
    assert_eq!(handed.len(), DECISIONS + tested_at(&written, tip));
    // The newest commit is tested first, by its ids, which sort as they were written.
    let differs = (0..DECISIONS).find(|&index| handed[index] != stored[index]);
    assert_eq!(
        differs, None,
        "the first payload handed otherwise than stored"
    );
    let kept: Vec<(i64, String)> = (0..DECISIONS)
        .step_by(2)
        .map(|index| (tip, format!("many-{index:05}")))
        .collect();
    assert_eq!(ids(&found)[..kept.len()], kept[..]);
}

/// A scope whose terms do not load fails a walk that lists one of its decisions, and no other: a walk that its bound
/// ends before that decision's commit is served, and so is one that goes on behind the commit. The store holds one
/// commit with a decision under each of `alpha`'s scopes, and behind it two commits of one decision each under the
/// first of them; the second scope's terms are then damaged. Of two scopes the walk reads the rows, of three the
/// commits, and either is served and refused alike.
///
/// Rejects a walk of the scopes' rows that judges a scope before it enters the commit of that scope's row: under a
/// bound of one decision the walk tests the newest commit, lists the one behind it, and ends before that one where
/// it meets the oldest commit, whose first row by the table's order is the damaged scope's; judged there, the walk
/// fails. Rejects as well one that reads a scope's rows and never judges it, which is served the damaged scope's
/// decision.
#[test]
fn a_scope_whose_terms_do_not_load_fails_the_walk_that_lists_its_decision_and_no_other() {
    for alphas in [2, 3] {
        let root = tempfile::tempdir().unwrap();
        let store = store_of_scopes(root.path(), alphas);
        let oldest = store.tip().unwrap();
        let [older, newest] = ["later-1", "later-2"].map(|key| {
            commit_under(&store, key, &["scope-a-0".to_string()]);
            (store.tip().unwrap(), format!("object-{key}-scope-a-0"))
        });
        let changed = connection(root.path())
            .execute(
                "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,set_values)
                 VALUES('scope-a-1',(SELECT MAX(ordinal)+1 FROM scope_term WHERE scope_id='scope-a-1'),
                        'branch','set',CAST('not json' AS BLOB))",
                [],
            )
            .unwrap();
        assert_eq!(changed, 1);
        let tip = store.tip().unwrap();
        assert!(matches!(
            walk(&store, tip, None, None, usize::MAX),
            Err(kernel::KernelError::CorruptCanonicalRow)
        ));
        let (bounded, _) = walk(&store, tip, None, None, 1).unwrap();
        let answered = (ids(&bounded), bounded.cut, bounded.by_scope);
        assert_eq!(answered, (vec![newest], Some(older.0), alphas == 2));
        let behind = (oldest, "object-zzzz");
        let (served, _) = walk(&store, tip, Some(behind), None, usize::MAX).unwrap();
        assert_eq!((ids(&served), served.by_scope), (Vec::new(), alphas == 2));
    }
}

/// A generator of the numbers a store is laid out by: the 64-bit linear congruential one of Knuth's MMIX.
struct Draws(u64);

impl Draws {
    /// A number below `bound`.
    fn below(&mut self, bound: u64) -> u64 {
        self.0 = (self.0)
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % bound
    }
}

/// The decision that a generated store holds for `row`: its summary holds the needle or does not, and its rationale
/// is [`rationale`]'s.
fn spec_of(row: &Row) -> DecisionSpec {
    let summary = match row.needle {
        true => "a line with the needle in it",
        false => "a line without it",
    };
    DecisionSpec {
        scope_id: row.scope.map(str::to_string),
        ..under_scope_a(
            &row.object_id,
            summary,
            rationale(row.scope, &row.object_id),
        )
    }
}

/// The shared scopes of a generated store, of which every third store holds the second.
const SHARED: [&str; 2] = ["scope-a-0", "scope-a-1"];

/// A store laid out by `seed`, and each decision it holds, in the order written: one or two shared scopes of `alpha`,
/// the scopes of the principals `hers` and `his`, and 2 to 12 commits of one to six decisions, each under one of
/// those scopes, under `beta`'s or under none, two in three holding the needle, in ids that sort against the order
/// written. Commits of `beta`'s alone stand between them, and up to three commits behind them retire one decision
/// each.
fn generated(root: &std::path::Path, seed: u64) -> (KernelStore, Vec<Row>) {
    let mut draws = Draws(seed);
    let store = KernelStore::open(root).unwrap();
    let shared = &SHARED[..1 + usize::from(seed.is_multiple_of(3))];
    let laid = store.commit(intent("domain"), |envelope| {
        envelope.insert_domain(DomainSpec {
            domain_id: "domain".to_string(),
            object_id: "domain-object".to_string(),
            name: "fixture".to_string(),
            source_kind: "fixture".to_string(),
            source_id: "domain".to_string(),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
        })?;
        for scope in shared {
            envelope.insert_scope(project_scope(scope, ALPHA_DIGEST))?;
        }
        envelope.insert_scope(project_scope("scope-b", BETA_DIGEST))?;
        Ok(String::new())
    });
    laid.unwrap();
    insert_principals(&store, &["hers".to_string(), "his".to_string()]);
    let commit = |key: String, rows: Vec<Row>| {
        let committed = store.commit(intent(&key), |envelope| {
            for row in &rows {
                envelope.insert_decision(spec_of(row))?;
                envelope.record_admission(judged(&row.object_id, EventKind::Other, None))?;
            }
            Ok(String::new())
        });
        committed.unwrap();
        let created = store.tip().unwrap();
        rows.into_iter().map(move |row| Row { created, ..row })
    };
    let row = |object_id: String, scope: Option<&'static str>, needle: bool| Row {
        created: 0,
        retired: None,
        object_id,
        scope,
        needle,
    };
    let mut written: Vec<Row> = Vec::new();
    for commit_index in 0..2 + draws.below(11) {
        // Which scopes the commits favour differs by store, so some stores hold no row of one scope.
        let favoured = draws.below(5);
        let rows = (0..1 + draws.below(6)).map(|index| {
            let scope = match (draws.below(9), favoured) {
                (0, _) => None,
                (1 | 2, _) | (5, 0) | (6, 0) => Some(SHARED[0]),
                (3, _) | (5, 1) | (6, 1) => Some("scope-hers"),
                (4, _) | (5, 2) => Some("scope-his"),
                (8, _) if shared.len() > 1 => Some(SHARED[1]),
                _ => Some("scope-b"),
            };
            let number = draws.below(1000);
            let object_id = format!("object-{number:03}-{commit_index:02}-{index}");
            row(object_id, scope, draws.below(3) != 0)
        });
        written.extend(commit(format!("rows-{commit_index}"), rows.collect()));
        if draws.below(3) == 0 {
            let alone = format!("beta-alone-{commit_index:02}");
            let rows = vec![row(alone.clone(), Some("scope-b"), true)];
            written.extend(commit(alone, rows));
        }
    }
    for retirement in 0..draws.below(4) {
        let position = draws.below(written.len() as u64) as usize;
        if written[position].retired.is_some() {
            continue;
        }
        let retired = store.commit(intent(&format!("retire-{retirement}")), |envelope| {
            envelope.retire_decision(&written[position].object_id)?;
            Ok(String::new())
        });
        retired.unwrap();
        written[position].retired = Some(store.tip().unwrap());
    }
    (store, written)
}

/// A position in serving order: a commit and an object id.
type Position = (i64, String);

/// What `written` gives a walk over `scopes` at `as_of` behind `after` under `bounds`: its candidates in serving
/// order, the commit it ends before, and each payload its test is handed beside the id of its decision, sorted, since
/// the walk promises its test no order. The decisions it tests are
/// those of `scopes` that the snapshot holds, behind the position, the newer commit first and in a commit the lower
/// id first. It tests whole commits, ends before the first commit that would bring the decisions tested past their
/// bound or that follows once their payloads have passed theirs, and tests its first commit whatever it holds. A
/// payload longer than the walk reads makes its decision a candidate that the test is not handed.
fn worked(
    written: &[Row],
    scopes: &[&str],
    as_of: i64,
    after: Option<&Position>,
    bounds: WalkBounds,
) -> (Vec<Position>, Option<i64>, Vec<(String, String)>) {
    let stands = |row: &&Row| {
        row.created <= as_of
            && row.retired.is_none_or(|retired| retired > as_of)
            && row.scope.is_some_and(|scope| scopes.contains(&scope))
            && after.is_none_or(|(created, object_id)| {
                row.created < *created || (row.created == *created && row.object_id > *object_id)
            })
    };
    let mut rows: Vec<&Row> = written.iter().filter(stands).collect();
    rows.sort_by(|left, right| {
        (right.created.cmp(&left.created)).then_with(|| left.object_id.cmp(&right.object_id))
    });
    let (mut candidates, mut handed, mut cut) = (Vec::new(), Vec::new(), None);
    let (mut tested, mut bytes) = (0, 0);
    for commit in rows.chunk_by(|left, right| left.created == right.created) {
        let past = tested + commit.len() > bounds.decisions || bytes > bounds.payload_bytes;
        if tested > 0 && past {
            cut = Some(commit[0].created);
            break;
        }
        for row in commit {
            let stored = serde_json::to_string(&spec_of(row).payload).unwrap();
            tested += 1;
            bytes += stored.len() as u64;
            let unread = stored.len() as u64 > bounds.largest_payload;
            if unread || row.needle {
                candidates.push((row.created, row.object_id.clone()));
            }
            if !unread {
                handed.push((row.object_id.clone(), stored));
            }
        }
    }
    handed.sort();
    (candidates, cut, handed)
}

/// Over 120 generated stores and four readers (no principal, each of the two principals, and one with no scope of
/// its own), at the tip and at an older snapshot, each walk gives what [`worked`] works from the written rows, in
/// its candidates, its cut, its tip and the payloads its test is handed, each with the id of its decision: a walk
/// with no bound; one behind a candidate and one behind a commit; each page of a walk bounded in its decisions or in
/// its payload bytes, and the pages laid one behind the other, which give the unbounded list; and a walk that reads
/// no payload. A reader of one or two scopes is walked by their rows, under a budget of those scopes' rows and one
/// more for each of them that holds a row, for the row at which the scope is judged, which the walk steps to again;
/// a reader of three, a principal in a store of two shared scopes, is walked by the commits.
///
/// Rejects a walk of two scopes that goes through the commit index, which steps to the rows of the other scopes and
/// spends the budget; one that takes the scopes one behind the other, which gives way or lists a commit's rows out
/// of serving order; one that ends at the first scope's last row; one that lists a row of another principal or of
/// the other project; one that lists a row at or before its position; one that judges a retirement at the tip and
/// not at the snapshot; one whose bounds count otherwise, which cuts a page at another commit; and one that reads
/// three scopes as it reads two, which leaves the third one's rows out.
#[test]
fn a_walk_gives_what_the_rows_give_and_steps_to_no_row_of_another_scope() {
    let (mut by_rows, mut by_commits, mut cuts, mut spent) = (0, 0, 0, 0);
    for seed in 1..=120 {
        let root = tempfile::tempdir().unwrap();
        let (store, written) = generated(root.path(), seed);
        let tip = store.tip().unwrap();
        let mut draws = Draws(seed ^ 0x5eed_5eed);
        let shared = &SHARED[..1 + usize::from(seed.is_multiple_of(3))];
        let everyone = ProjectScope::new(ALPHA_DIGEST).unwrap();
        let of = |name: &str| everyone.clone().with_entity(&format!("principal:{name}"));
        let readers = [
            (everyone.clone(), None),
            (of("hers"), Some("scope-hers")),
            (of("his"), Some("scope-his")),
            (of("nobody"), None),
        ];
        for (reader, own) in &readers {
            let scopes: Vec<&str> = shared.iter().copied().chain(*own).collect();
            let of_scopes = |row: &&Row| row.scope.is_some_and(|scope| scopes.contains(&scope));
            let reads_rows = scopes.len() <= 2;
            let judged = |scope: &&&str| written.iter().any(|row| row.scope == Some(**scope));
            let budget =
                written.iter().filter(of_scopes).count() + scopes.iter().filter(judged).count();
            store.set_matching_walk_rows_for_test(if reads_rows { budget } else { usize::MAX });
            // A walk by the commits steps at the tip to each row that no commit retired.
            let standing = written.iter().filter(|row| row.retired.is_none()).count();
            spent += usize::from(reads_rows && standing > budget);
            for as_of in [tip, 2 + draws.below(tip as u64 - 1) as i64] {
                let what = format!("seed {seed}, scopes {scopes:?}, at {as_of} of {tip}");
                let held = |after: Option<&Position>, bounds: WalkBounds| {
                    let what = format!("{what} behind {after:?} under {bounds:?}");
                    let behind = after.map(|(created, object_id)| (*created, object_id.as_str()));
                    let (found, mut handed) = walk_by(&store, reader, as_of, behind, None, bounds)
                        .unwrap_or_else(|error| panic!("{what}: {error:?}"));
                    handed.sort();
                    let (candidates, cut, tested) = worked(&written, &scopes, as_of, after, bounds);
                    let answered = (ids(&found), found.cut, found.tip);
                    assert_eq!(answered, (candidates, cut, tip), "{what}");
                    assert_eq!(handed, tested, "{what}");
                    assert_eq!(found.by_scope, reads_rows, "{what}");
                    found
                };
                let listed = ids(&held(None, UNBOUNDED));
                by_rows += usize::from(scopes.len() == 2 && !listed.is_empty());
                by_commits += usize::from(!reads_rows && !listed.is_empty());

                // Behind one of the candidates, and behind a commit whole.
                if !listed.is_empty() {
                    let position = draws.below(listed.len() as u64) as usize;
                    let after = &listed[position];
                    let behind = ids(&held(Some(after), UNBOUNDED));
                    assert_eq!(behind, listed[position + 1..], "{what} behind {after:?}");
                    let commit = (after.0, String::new());
                    let from = ids(&held(Some(&commit), UNBOUNDED));
                    let older: Vec<_> = (listed.iter().filter(|row| row.0 <= after.0))
                        .cloned()
                        .collect();
                    assert_eq!(from, older, "{what} from commit {}", after.0);
                }

                // Page by page, under a bound on the decisions tested and under one on their payload bytes.
                let decisions = 1 + draws.below(4) as usize;
                let payload_bytes = 40 + draws.below(200);
                for bounds in [
                    WalkBounds {
                        decisions,
                        ..UNBOUNDED
                    },
                    WalkBounds {
                        payload_bytes,
                        ..UNBOUNDED
                    },
                ] {
                    let (mut pages, mut after) = (Vec::new(), None);
                    for page in 0.. {
                        let ends = page <= written.len();
                        assert!(ends, "{what}: the pages of {bounds:?} do not end");
                        let found = held(after.as_ref(), bounds);
                        pages.extend(ids(&found));
                        let Some(cut) = found.cut else { break };
                        cuts += usize::from(scopes.len() == 2);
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
                let all = ids(&held(None, unread)).len();
                let at_snapshot = |row: &&Row| {
                    row.created <= as_of && row.retired.is_none_or(|retired| retired > as_of)
                };
                let standing = written.iter().filter(of_scopes).filter(at_snapshot);
                assert_eq!(all, standing.count(), "{what}");
            }
        }
    }
    // The stores did exercise both forms, the cuts of the walk of two scopes, and a budget that a walk by the
    // commits spends.
    assert!(
        by_rows >= 400 && by_commits >= 100 && cuts >= 1_000 && spent >= 300,
        "{by_rows} walks of two scopes, {by_commits} of three, {cuts} cuts, {spent} budgets the commits spend"
    );
}

/// A user's event of `kind` on the decision `object`, which cites `approval`.
fn judged(object: &str, kind: EventKind, approval: Option<&str>) -> AdmissionRequest {
    AdmissionRequest {
        candidate_id: None,
        subject_object_id: Some(object.to_string()),
        source_class: Some(SourceClass::ExplicitUser),
        taint_class: Some(TaintClass::UserExplicit),
        event: AdmissionEvent {
            kind,
            trigger_object_id: None,
            approval_object_id: approval.map(str::to_string),
            evidence_id: None,
            reason: "fixture".to_string(),
        },
    }
}

/// Commits what `write` writes, under the key `key`, and answers the commit.
fn commit(
    store: &KernelStore,
    key: &str,
    write: impl FnOnce(&mut Envelope<'_>) -> Result<(), KernelError>,
) -> i64 {
    let receipt = store.commit(intent(key), |envelope| {
        write(envelope)?;
        Ok(String::new())
    });
    receipt.unwrap().commit_seq
}

/// The stored payload of `spec`.
fn stored_text(spec: &DecisionSpec) -> String {
    serde_json::to_string(&spec.payload).unwrap()
}

/// A walk hands its test no text of a decision that its own newest admission hides on every surface: one rejected,
/// contradicted or quarantined, or of the class `secret`, each holding the needle. At the snapshot ahead of its
/// rejection, contradiction or quarantine, read behind it, the walk still hands it over. The decision stands between a
/// newer and an older one and counts toward neither bound: each bound cuts the walk where it cuts one of the other two
/// alone, and so at no commit of the hidden one. One too long to read is no candidate either. A
/// walk that tests the text fails here, and so does one that counts such a decision where a bound would end it.
#[test]
fn a_decision_its_own_admission_hides_everywhere_counts_toward_no_bound_and_is_not_tested() {
    for alphas in 1..=3 {
        for (kind, event) in [
            ("quarantined", Some(EventKind::Quarantine)),
            ("rejected", Some(EventKind::ExplicitReject)),
            ("contradicted", Some(EventKind::Contradict)),
            ("secret", None),
        ] {
            let root = tempfile::tempdir().unwrap();
            let store = store_of_no_decision(root.path(), alphas);
            let older = under_scope_a("older", "the needle", "older".to_string());
            let mut hidden = under_scope_a("hidden", "the needle", kind.to_string());
            let newer = under_scope_a("newer", "the needle", "newer".to_string());
            if event.is_none() {
                hidden.sensitivity = Sensitivity::Secret;
            }
            let [older_text, hidden_text, newer_text] = [&older, &hidden, &newer].map(stored_text);
            let write = |spec: DecisionSpec| {
                let object = spec.object_id.clone();
                commit(&store, &object, |envelope| {
                    envelope.insert_decision(spec)?;
                    envelope.record_admission(judged(&object, EventKind::Other, None))?;
                    Ok(())
                })
            };
            let [oldest, _, newest] = [older, hidden, newer].map(write);
            let mut tip = newest;
            if let Some(event) = event {
                tip = commit(&store, "event", |envelope| {
                    envelope.record_admission(judged("hidden", event, None))?;
                    Ok(())
                });
                let (_, handed) = walk(&store, newest, None, None, usize::MAX).unwrap();
                let all = [&newer_text[..], &hidden_text, &older_text];
                assert_eq!(handed, all, "ahead of {kind}");
            }
            let (of_newer, of_hidden) = (newer_text.len() as u64, hidden_text.len() as u64);
            let of = |decisions, payload_bytes, largest_payload| WalkBounds {
                decisions,
                payload_bytes,
                largest_payload,
            };
            let first = (newest, "newer".to_string());
            let listed = vec![first.clone(), (oldest, "older".to_string())];
            let cut_at = |commit| (vec![first.clone()], vec![newer_text.clone()], Some(commit));
            let whole = (listed.clone(), vec![newer_text.clone(), older_text], None);
            for (bounds, expected) in [
                (UNBOUNDED, &whole),
                (of(3, u64::MAX, u64::MAX), &whole),
                (of(2, u64::MAX, u64::MAX), &whole),
                (of(1, u64::MAX, u64::MAX), &cut_at(oldest)),
                (of(usize::MAX, of_newer + of_hidden - 1, u64::MAX), &whole),
                (of(usize::MAX, of_newer, u64::MAX), &whole),
                (of(usize::MAX, of_newer - 1, u64::MAX), &cut_at(oldest)),
                (of(usize::MAX, u64::MAX, 0), &(listed, vec![], None)),
            ] {
                let (found, handed) = walk_within(&store, tip, None, None, bounds).unwrap();
                assert_eq!(found.by_scope, alphas < 3);
                assert_eq!(
                    &(ids(&found), handed, found.cut),
                    expected,
                    "{kind} under {bounds:?}"
                );
            }
        }
    }
}

/// A served decision whose rows the served read fails on keeps its place where a bound ends a walk, so that who reads it
/// by its id meets the damage, and a hidden one asked for beside it keeps none. Four commits hold a decision each, of
/// the needle: `older`, `damaged`, whose registry row holds a domain that is no text, `hidden`, which has no admission,
/// and `newest`. By hand: a bound of one decision ends the walk before `damaged`, and one of two before `older`. Rejects
/// a walk that takes what it cannot read for hidden, which goes on past both, and one that lets one damaged row keep
/// each decision asked for with it, which ends the second walk at `damaged`.
#[test]
fn a_served_decision_that_does_not_read_keeps_its_place_at_a_bound_and_a_hidden_one_none() {
    let root = tempfile::tempdir().unwrap();
    let store = store_of_no_decision(root.path(), 1);
    let [older, damaged, _, newest] = ["older", "damaged", "hidden", "newest"].map(|object| {
        commit(&store, object, |envelope| {
            envelope.insert_decision(under_scope_a(object, "the needle", String::new()))?;
            if object != "hidden" {
                envelope.record_admission(judged(object, EventKind::Other, None))?;
            }
            Ok(())
        })
    });
    let connection = connection(root.path());
    for check in [
        DbConfig::SQLITE_DBCONFIG_ENABLE_FKEY,
        DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER,
    ] {
        connection.set_db_config(check, false).unwrap();
    }
    let damage =
        "UPDATE object_registry SET domain_id=CAST(x'ff' AS TEXT) WHERE object_id='damaged'";
    assert_eq!(connection.execute(damage, []), Ok(1));
    let of = |decisions| WalkBounds {
        decisions,
        ..UNBOUNDED
    };
    for (bounds, listed, cut) in [
        (of(1), &[(newest, "newest")][..], damaged),
        (of(2), &[(newest, "newest"), (damaged, "damaged")], older),
    ] {
        let (found, _) = walk_within(&store, newest, None, None, bounds).unwrap();
        let listed = listed.iter().map(|(at, id)| (*at, (*id).to_string()));
        let by_hand = (listed.collect(), Some(cut));
        assert_eq!((ids(&found), found.cut), by_hand, "under {bounds:?}");
    }
}

/// Over generated stores, the walks that go on behind each cut end where they end in the same store without its hidden
/// decisions, under every bound in rows and in bytes, and keep the same decisions of those that a surface serves. A
/// decision is hidden by its own rejection, by an older admission of the class `secret`, which only the served read
/// tells, or for want of an admission; in the other store it stands under the other project's scope. So neither the
/// number of a Find's pages nor what each holds says that such a decision is there. It rejects a walk that counts one
/// of the three kinds, and one that takes a decision that a surface serves out of what it counted.
#[test]
fn hidden_decisions_move_no_end_of_a_walk() {
    #[derive(Clone, Copy, PartialEq)]
    enum Kind {
        Seen,
        Rejected,
        Folded,
        Unadmitted,
    }
    const KINDS: [Kind; 6] = [
        Kind::Seen,
        Kind::Seen,
        Kind::Seen,
        Kind::Rejected,
        Kind::Folded,
        Kind::Unadmitted,
    ];
    let mut cuts = 0;
    for seed in 0..6_u64 {
        let alphas = seed as usize % 3 + 1;
        let mut state = seed;
        let mut below = |bound: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) as usize % bound
        };
        let rows: Vec<Vec<(Kind, bool, usize)>> = (0..10)
            .map(|_| {
                let of_one = |_| (KINDS[below(KINDS.len())], below(3) > 0, below(40));
                (0..3).map(of_one).collect()
            })
            .collect();
        let laid = |has_hidden: bool| {
            let root = tempfile::tempdir().unwrap();
            let store = store_of_no_decision(root.path(), alphas);
            for (at, rows) in rows.iter().enumerate() {
                commit(&store, &format!("rows-{at}"), |envelope| {
                    for (row, (kind, needle, width)) in rows.iter().enumerate() {
                        let id = format!("object-{at:02}-{row}");
                        let text = if *needle { "the needle" } else { "a line" };
                        let mut spec = under_scope_a(&id, text, "x".repeat(*width));
                        let scope = ["scope-a", "scope-a2", "scope-a3"][row % alphas];
                        spec.scope_id = Some(scope.to_string());
                        if !has_hidden && *kind != Kind::Seen {
                            spec.scope_id = Some("scope-b".to_string());
                        }
                        envelope.insert_decision(spec)?;
                        if *kind == Kind::Unadmitted {
                            continue;
                        }
                        envelope.record_admission(judged(&id, EventKind::Other, None))?;
                        match kind {
                            Kind::Rejected => {
                                envelope.record_admission(judged(
                                    &id,
                                    EventKind::ExplicitReject,
                                    None,
                                ))?;
                            }
                            Kind::Folded => {
                                envelope.record_admission(judged(
                                    &id,
                                    EventKind::MarkStale,
                                    None,
                                ))?;
                            }
                            Kind::Seen | Kind::Unadmitted => {}
                        }
                    }
                    Ok(())
                });
                for (row, _) in (rows.iter().enumerate()).filter(|(_, row)| row.0 == Kind::Folded) {
                    let secret = "UPDATE admission_decisions SET sensitivity_class='secret'
                         WHERE subject_object_id=?1 AND admission_decision_id=(SELECT MIN(admission_decision_id)
                                 FROM admission_decisions WHERE subject_object_id=?1)";
                    let id = format!("object-{at:02}-{row}");
                    assert_eq!(connection(root.path()).execute(secret, [id]), Ok(1));
                }
            }
            (root, store)
        };
        let is_seen = |id: &str| {
            let at = |range: std::ops::Range<usize>| id[range].parse::<usize>().unwrap();
            rows[at(7..9)][at(10..11)].0 == Kind::Seen
        };
        let stores = [laid(true), laid(false)];
        for (most, bytes) in (1..12)
            .map(|most| (most, u64::MAX))
            .chain((1..12).map(|step| (usize::MAX, step * 60)))
        {
            let bounds = WalkBounds {
                decisions: most,
                payload_bytes: bytes,
                largest_payload: u64::MAX,
            };
            let pages = stores.each_ref().map(|(_, store)| {
                let tip = store.tip().unwrap();
                let (mut pages, mut after) = (Vec::new(), None);
                loop {
                    let behind = after.map(|commit| (commit, ""));
                    let (found, _) = walk_within(store, tip, behind, None, bounds).unwrap();
                    let mut kept = ids(&found);
                    kept.retain(|(_, id)| is_seen(id));
                    pages.push((kept, found.cut));
                    after = found.cut;
                    if after.is_none() {
                        return pages;
                    }
                }
            });
            cuts += pages[1].len() - 1;
            assert_eq!(pages[0], pages[1], "store {seed} under {bounds:?}");
        }
    }
    assert!(cuts > 100, "{cuts} cuts");
}

/// Over generated stores, which hide a decision by its own admission or for want of one alone, and at each of their
/// snapshots, a walk leaves untested each admitted decision that no surface serves there, as the served read answers
/// it, and no other: none that a surface serves, one whose newer admission serves it again among them, and none that has
/// no admission. A walk that goes on behind the position of an older commit judges each decision the same. The counts at
/// the end say that the stores held what this is for: decisions served again behind a snapshot that left them untested,
/// decisions hidden behind one that tested them, decisions hidden and served by two admissions of one commit, and ones
/// with none. A walk
/// that judges by another admission than the served read takes for the newest fails here, and so does one that judges at
/// another snapshot than its own.
#[test]
fn a_walk_leaves_untested_only_admitted_decisions_that_no_surface_serves_at_its_snapshot() {
    const ROUNDS: usize = 8;
    let (mut served_again, mut hidden_later, mut both_at_once, mut unadmitted) = (0, 0, 0, 0);
    for seed in 0..8_u64 {
        let root = tempfile::tempdir().unwrap();
        let alphas = 1 + (seed % 3) as usize;
        let store = store_of_no_decision(root.path(), alphas);
        commit(&store, "approval", |envelope| {
            let mut approval = under_scope_a("approval", "an approval", String::new());
            approval.scope_id = None;
            approval.decision_kind = "adr_accepted".to_string();
            envelope.insert_decision(approval)?;
            envelope.record_admission(judged("approval", EventKind::AcceptedAdr, None))?;
            Ok(())
        });
        let mut state = seed;
        let mut below = |bound: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) as usize % bound
        };
        // Each decision with the round that wrote it and whether it has an admission.
        let mut written: Vec<(usize, DecisionSpec, bool)> = Vec::new();
        let mut snapshots = Vec::new();
        for round in 0..ROUNDS {
            let snapshot = commit(&store, &format!("round-{round}"), |envelope| {
                for row in 0..4 {
                    let object = format!("object-{round}-{row}");
                    let mut spec = under_scope_a(&object, "the needle", object.clone());
                    // The stores hold one, two and three scopes of `alpha` in turn, and a decision under each.
                    if alphas > 1 && row % 2 == 1 {
                        spec.scope_id = Some("scope-a2".to_string());
                    } else if alphas > 2 && row == 2 {
                        spec.scope_id = Some("scope-a3".to_string());
                    }
                    if below(6) == 0 {
                        spec.sensitivity = Sensitivity::Secret;
                    }
                    let admitted = below(6) > 0;
                    envelope.insert_decision(spec.clone())?;
                    if admitted {
                        envelope.record_admission(judged(&object, EventKind::Other, None))?;
                    }
                    written.push((round, spec, admitted));
                }
                let mut hides_here = BTreeMap::new();
                for _ in 0..8 {
                    let (_, spec, admitted) = &written[below(written.len())];
                    // A mark of stale that cites an approval has a surface serve a decision hidden so again, labeled.
                    let (kind, approval, hides) = match below(6) {
                        0 => (EventKind::ExplicitReject, None, true),
                        1 => (EventKind::Contradict, None, true),
                        2 => (EventKind::Quarantine, None, true),
                        _ => (EventKind::MarkStale, Some("approval"), false),
                    };
                    if *admitted {
                        envelope.record_admission(judged(&spec.object_id, kind, approval))?;
                        let last = hides_here.insert(&spec.object_id, hides);
                        let is_secret = spec.sensitivity == Sensitivity::Secret;
                        both_at_once += usize::from(last == Some(!hides) && !is_secret);
                    }
                }
                Ok(())
            });
            snapshots.push(snapshot);
        }
        let mut left_before = BTreeMap::new();
        for (round, &as_of) in snapshots.iter().enumerate() {
            let (found, handed) = walk(&store, as_of, None, None, usize::MAX).unwrap();
            assert_eq!(found.by_scope, alphas < 3);
            let half = round / 2;
            let position = Some((snapshots[half], ""));
            let (_, behind) = walk(&store, as_of, position, None, usize::MAX).unwrap();
            let served: BTreeSet<String> = (Surface::ALL.iter())
                .flat_map(|surface| store.visible_as_of(*surface, as_of).unwrap().rows)
                .map(|row| row.object.object_id)
                .collect();
            for (wrote, spec, admitted) in written.iter().filter(|(wrote, ..)| *wrote <= round) {
                let untested = !handed.contains(&stored_text(spec));
                let is_served = served.contains(&spec.object_id);
                assert_eq!(
                    untested,
                    *admitted && !is_served,
                    "{} of store {seed} at round {round}, served: {is_served}",
                    spec.object_id
                );
                if *wrote <= half {
                    let untested_behind = !behind.contains(&stored_text(spec));
                    let object = &spec.object_id;
                    assert_eq!(
                        untested_behind, untested,
                        "{object} of store {seed} at round {round}, behind a position"
                    );
                }
                unadmitted += usize::from(!admitted);
                match left_before.insert(&spec.object_id, untested) {
                    Some(true) if !untested => served_again += 1,
                    Some(false) if untested => hidden_later += 1,
                    _ => {}
                }
            }
        }
    }
    let reached = [served_again, hidden_later, both_at_once, unadmitted];
    assert!(reached.iter().all(|count| *count > 0), "{reached:?}");
}

/// A walk judges a decision by the one admission that the served read takes for its newest own, and by nothing else that
/// hides it. `folded` has an older admission of the class `secret`, for which no surface serves it: the walk tests it and
/// keeps it, which one that asks what the surfaces serve does not. `tied` has two admissions of one commit, of which the
/// one of the lesser id hides it and was inserted last: a surface serves it, and a walk that takes the row inserted last
/// leaves it out. The kernel writes the ids of a commit in order, so that row is written by hand.
#[test]
fn a_walk_judges_by_the_admission_of_the_greatest_id_and_by_no_older_one() {
    let root = tempfile::tempdir().unwrap();
    let store = store_of_no_decision(root.path(), 1);
    let specs = ["folded", "tied"].map(|id| under_scope_a(id, "the needle", id.to_string()));
    let written = commit(&store, "written", |envelope| {
        for spec in &specs {
            envelope.insert_decision(spec.clone())?;
            envelope.record_admission(judged(&spec.object_id, EventKind::Other, None))?;
        }
        Ok(())
    });
    let tip = commit(&store, "newer", |envelope| {
        envelope.record_admission(judged("folded", EventKind::MarkStale, None))?;
        Ok(())
    });
    let by_hand = connection(root.path());
    let secret = "UPDATE admission_decisions SET sensitivity_class='secret'
         WHERE subject_object_id='folded' AND commit_seq=?1";
    assert_eq!(by_hand.execute(secret, [written]), Ok(1));
    let hiding = "CREATE TEMP TABLE copied AS SELECT * FROM admission_decisions WHERE subject_object_id='tied';
         UPDATE copied SET admission_decision_id='!',visibility='audit_only';
         INSERT INTO admission_decisions SELECT * FROM copied";
    by_hand.execute_batch(hiding).unwrap();

    let (found, handed) = walk(&store, tip, None, None, usize::MAX).unwrap();
    assert_eq!(handed, specs.each_ref().map(stored_text));
    let both = ["folded", "tied"].map(|id| (written, id.to_string()));
    assert_eq!(ids(&found), both);
    let rows = store.visible_as_of(Surface::ExplicitSearch, tip).unwrap();
    let served: Vec<_> = (rows.rows.into_iter())
        .map(|row| row.object.object_id)
        .collect();
    assert_eq!(served, ["tied"]);
}

/// A walk of two scopes' rows holds the rule on a decision that its own admission hides everywhere, for a hidden
/// decision of each scope: it hands its test the text of neither, lists neither, and counts neither toward its bounds
/// in the one list of the two scopes' rows. Five decisions stand in five commits, each holding the
/// needle: `older` and `rejected` under `scope-a`, `middle` and `secret` under `scope-a2`, `newer` under `scope-a`,
/// and behind them a commit of `beta`'s alone. By hand: the candidates are `newer`, `middle` and `older`. A bound of
/// one decision ends the walk before `middle`'s commit, one of two before `older`'s, and one of three nowhere. A bound
/// in bytes one short of the payload of `newer` ends it before `middle`'s commit, one that it meets before `older`'s,
/// and one that `newer` and `middle` meet nowhere. The
/// walk steps to its five rows and to two of them again, under a budget of seven rows, which a walk by the commits
/// spends on `beta`'s three.
///
/// Rejects a walk of two scopes that tests a hidden decision's text or lists one; one that counts a hidden decision of
/// either scope, which moves a cut to a newer commit; and one that counts for each scope by itself.
#[test]
fn a_walk_of_two_scopes_counts_and_tests_no_hidden_decision_of_either() {
    let root = tempfile::tempdir().unwrap();
    let store = store_of_no_decision(root.path(), 2);
    let of = |object: &str, scope: &str| DecisionSpec {
        scope_id: Some(scope.to_string()),
        ..under_scope_a(object, "the needle", object.to_string())
    };
    let mut specs = [
        of("older", "scope-a"),
        of("rejected", "scope-a"),
        of("middle", "scope-a2"),
        of("secret", "scope-a2"),
        of("newer", "scope-a"),
    ];
    specs[3].sensitivity = Sensitivity::Secret;
    let [older_text, _, middle_text, _, newer_text] = specs.each_ref().map(stored_text);
    let [older, _, middle, _, newer] = specs.map(|spec| {
        let object = spec.object_id.clone();
        commit(&store, &object, |envelope| {
            envelope.insert_decision(spec)?;
            envelope.record_admission(judged(&object, EventKind::Other, None))?;
            Ok(())
        })
    });
    commit_beta(&store, 0);
    let tip = commit(&store, "event", |envelope| {
        envelope.record_admission(judged("rejected", EventKind::ExplicitReject, None))?;
        Ok(())
    });
    store.set_matching_walk_rows_for_test(7);

    let kept = |commits: &[(i64, &str)]| -> Vec<(i64, String)> {
        let kept = commits.iter();
        kept.map(|(commit, object)| (*commit, (*object).to_string()))
            .collect()
    };
    let first = (kept(&[(newer, "newer")]), vec![newer_text.clone()]);
    let two = (
        kept(&[(newer, "newer"), (middle, "middle")]),
        vec![newer_text.clone(), middle_text.clone()],
    );
    let all = (
        kept(&[(newer, "newer"), (middle, "middle"), (older, "older")]),
        vec![newer_text.clone(), middle_text.clone(), older_text],
    );
    let decisions = |decisions| WalkBounds {
        decisions,
        ..UNBOUNDED
    };
    let bytes = |payload_bytes| WalkBounds {
        payload_bytes,
        ..UNBOUNDED
    };
    let of_one = newer_text.len() as u64;
    let of_two = of_one + middle_text.len() as u64;
    for (bounds, (listed, tested), cut) in [
        (UNBOUNDED, &all, None),
        (decisions(3), &all, None),
        (decisions(2), &two, Some(older)),
        (decisions(1), &first, Some(middle)),
        (bytes(of_one - 1), &first, Some(middle)),
        (bytes(of_one), &two, Some(older)),
        (bytes(of_two), &all, None),
    ] {
        let (found, handed) = walk_within(&store, tip, None, None, bounds).unwrap();
        let answered = (ids(&found), handed, found.cut, found.by_scope);
        let by_hand = (listed.clone(), tested.clone(), cut, true);
        assert_eq!(answered, by_hand, "under {bounds:?}");
    }
}
