//! A measurement of outside seat h380, kept on its own branch: what the Kernel's applicability engine answers for the
//! anchor that the daemon's capture writes with every memory. That anchor is `reachable_from` the commit that HEAD
//! named when the statement was captured, and it carries no capture of that commit (`anchor_spec` in
//! `crates/daemon/src/memory_capture/cite.rs`). The shipped daemon links no part of the engine, so none of these
//! answers reaches a reader today. Beside the daemon's form stands the form that the engine's own fixtures write, with
//! the commit's capture, and the daemon's form for a commit that the repository does not hold.
//!
//! The expected states are worked by hand from the states' own definitions: `Current` where the commit is an ancestor of
//! HEAD or the capture finds its patch again, `Historical` where it is neither, `Uncertain` where the commit is not
//! in the repository and nothing was captured.

#![cfg(feature = "test-support")]

#[path = "support/applicability_fixtures.rs"]
mod applicability_fixtures;
#[path = "support/git_fixtures.rs"]
mod git_fixtures;

use applicability_fixtures::{candidate, intent, reachable_anchor};
use git_fixtures::{commit_snapshot, init_repo, materialize, set_head_detached};
use kernel::applicability::{
    ApplicabilityCandidate, ApplicabilityEngine, ApplicabilityRequest, ApplicabilityState,
    EvalBudget,
};
use kernel::{
    AnchorRowSpec, DecisionPayload, DecisionSpec, DomainSpec, KernelStore, QueryContext,
    ScopeMatchContext, Sensitivity,
};

use ApplicabilityState::{Current, Historical, Uncertain};

const DOMAIN: &str = "memory";
const AS_THE_DAEMON_WRITES_IT: &str = "said-here";
const WITH_THE_COMMITS_CAPTURE: &str = "said-here-captured";
const OF_A_COMMIT_NOT_HELD: &str = "said-elsewhere";

/// A store that holds one decision for each object the engine is asked about.
fn store_with(root: &std::path::Path, object_ids: &[&str]) -> KernelStore {
    let store = KernelStore::open(root).unwrap();
    let seed = |key: &str| intent("h380", key, '0');
    store
        .commit(seed("domain"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: DOMAIN.to_string(),
                object_id: "domain-object".to_string(),
                name: "fixture".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    for (index, object_id) in object_ids.iter().enumerate() {
        store
            .commit(seed(object_id), |envelope| {
                envelope.insert_decision(DecisionSpec {
                    decision_id: format!("decision-{index}"),
                    object_id: (*object_id).to_string(),
                    domain_id: DOMAIN.to_string(),
                    proposition_id: None,
                    scope_id: None,
                    anchor_id: None,
                    evidence_id: None,
                    decision_kind: "CONSTRAINT".to_string(),
                    payload: DecisionPayload {
                        summary: "Merge nothing into the release branch on a Friday.".to_string(),
                        rationale: String::new(),
                    },
                    source_kind: "assistant".to_string(),
                    source_id: format!("decision-{index}"),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                })?;
                Ok(String::new())
            })
            .unwrap();
    }
    store
}

/// The anchor row of `AnchorValue::ReachableFrom { oid, captures: Vec::new() }`, which is what the daemon's capture
/// inserts: the kind, the commit, and no payload.
fn as_the_daemon_writes_it(anchor_id: &str, oid: String) -> AnchorRowSpec {
    AnchorRowSpec {
        anchor_id: anchor_id.to_string(),
        anchor_kind: "reachable_from".to_string(),
        reachable_from_oid: Some(oid),
        ..AnchorRowSpec::default()
    }
}

#[test]
fn the_capture_anchor_by_what_became_of_the_commit_it_names() {
    let store_dir = tempfile::tempdir().unwrap();
    let repo_dir = tempfile::tempdir().unwrap();
    let fixture = init_repo(repo_dir.path());
    let repo = &fixture.repo;
    let one = ("f.txt", "one\n");
    let two = ("f.txt", "two\n");
    let rule = ("g.txt", "change\n");
    let more = ("h.txt", "more\n");
    let base = commit_snapshot(repo, "main", &[], &[one], "base", 1);
    // HEAD named this commit of a feature branch when the rule was said.
    let said = commit_snapshot(repo, "feature", &[base], &[one, rule], "said", 2);
    let went_on = commit_snapshot(repo, "feature", &[said], &[one, rule, more], "on", 3);
    let main_tip = commit_snapshot(repo, "main", &[base], &[two], "advance", 4);
    let merged = commit_snapshot(
        repo,
        "main",
        &[main_tip, went_on],
        &[two, rule, more],
        "merge",
        5,
    );
    // The same change on another parent, as a rebase or a cherry-pick leaves it.
    let rebased = commit_snapshot(repo, "rebased", &[main_tip], &[two, rule], "said", 6);
    // The branch's whole change as one commit of another branch.
    let squashed = commit_snapshot(
        repo,
        "squashed",
        &[main_tip],
        &[two, rule, more],
        "squash",
        7,
    );
    // The change taken back on the branch itself.
    let reverted = commit_snapshot(repo, "feature", &[went_on], &[one, more], "revert", 8);

    let objects = [
        AS_THE_DAEMON_WRITES_IT,
        WITH_THE_COMMITS_CAPTURE,
        OF_A_COMMIT_NOT_HELD,
    ];
    let store = store_with(store_dir.path(), &objects);
    let candidates = [
        ApplicabilityCandidate {
            anchor: Some(as_the_daemon_writes_it("anchor-bare", said.to_string())),
            ..candidate(AS_THE_DAEMON_WRITES_IT)
        },
        ApplicabilityCandidate {
            anchor: Some(reachable_anchor(&fixture, "anchor-captured", said)),
            ..candidate(WITH_THE_COMMITS_CAPTURE)
        },
        ApplicabilityCandidate {
            anchor: Some(as_the_daemon_writes_it("anchor-absent", "bb".repeat(20))),
            ..candidate(OF_A_COMMIT_NOT_HELD)
        },
    ];
    let query = QueryContext::default();
    let scope = ScopeMatchContext::new();

    let checkouts = [
        ("the commit itself", said, [Current, Current, Uncertain]),
        (
            "a later commit of the branch",
            went_on,
            [Current, Current, Uncertain],
        ),
        (
            "another branch",
            main_tip,
            [Historical, Historical, Uncertain],
        ),
        (
            "a merge of the branch",
            merged,
            [Current, Current, Uncertain],
        ),
        (
            "the change rebased",
            rebased,
            [Historical, Current, Uncertain],
        ),
        (
            "the branch squashed",
            squashed,
            [Historical, Historical, Uncertain],
        ),
        (
            "the change reverted on the branch",
            reverted,
            [Current, Current, Uncertain],
        ),
    ];
    let mut observed = Vec::new();
    for (name, head, _) in &checkouts {
        set_head_detached(repo, *head);
        materialize(repo, *head);
        let report = ApplicabilityEngine::new()
            .evaluate(
                &store,
                &ApplicabilityRequest {
                    checkout_path: repo_dir.path(),
                    query: &query,
                    scope_context: &scope,
                    candidates: &candidates,
                    actor: "h380",
                    observed_at: 42,
                },
                &EvalBudget::unbounded(),
            )
            .unwrap();
        let state = |object_id: &str| {
            let found = report.objects.iter().find(|o| o.object_id == object_id);
            found.expect("every candidate is judged").state
        };
        let states = objects.map(state);
        let served: Vec<&str> = report
            .auto_injectable()
            .map(|object| object.object_id.as_str())
            .collect();
        eprintln!("HEAD at {name}: {states:?}; the engine would inject {served:?}");
        observed.push(states);
    }
    let expected: Vec<_> = checkouts.iter().map(|(_, _, states)| *states).collect();
    assert_eq!(observed, expected);
}

/// The engine's states for `candidates` with HEAD detached at `head` of the repository at `root`.
fn states_at(
    store: &KernelStore,
    fixture: &git_fixtures::FixtureRepo,
    head: gix::ObjectId,
    candidates: &[ApplicabilityCandidate],
) -> Vec<ApplicabilityState> {
    set_head_detached(&fixture.repo, head);
    materialize(&fixture.repo, head);
    let report = ApplicabilityEngine::new()
        .evaluate(
            store,
            &ApplicabilityRequest {
                checkout_path: &fixture.root,
                query: &QueryContext::default(),
                scope_context: &ScopeMatchContext::new(),
                candidates,
                actor: "h380",
                observed_at: 42,
            },
            &EvalBudget::unbounded(),
        )
        .unwrap();
    report.objects.iter().map(|object| object.state).collect()
}

#[test]
fn the_capture_anchor_behind_an_amend_at_an_older_commit_and_in_a_clone_without_the_branch() {
    let store_dir = tempfile::tempdir().unwrap();
    let repo_dir = tempfile::tempdir().unwrap();
    let clone_dir = tempfile::tempdir().unwrap();
    let fixture = init_repo(repo_dir.path());
    let repo = &fixture.repo;
    let one = ("f.txt", "one\n");
    let two = ("f.txt", "two\n");
    let rule = ("g.txt", "change\n");
    let base = commit_snapshot(repo, "main", &[], &[one], "base", 1);
    let said = commit_snapshot(repo, "feature", &[base], &[one, rule], "said", 2);
    // The same change under another message and time, as `git commit --amend` leaves it.
    let amended = commit_snapshot(repo, "amended", &[base], &[one, rule], "said, reworded", 3);
    let main_tip = commit_snapshot(repo, "main", &[base], &[two], "advance", 4);
    let rebased = commit_snapshot(repo, "rebased", &[main_tip], &[two, rule], "said", 6);

    let objects = [AS_THE_DAEMON_WRITES_IT, WITH_THE_COMMITS_CAPTURE];
    let store = store_with(store_dir.path(), &objects);
    let candidates = [
        ApplicabilityCandidate {
            anchor: Some(as_the_daemon_writes_it("anchor-bare", said.to_string())),
            ..candidate(AS_THE_DAEMON_WRITES_IT)
        },
        ApplicabilityCandidate {
            anchor: Some(reachable_anchor(&fixture, "anchor-captured", said)),
            ..candidate(WITH_THE_COMMITS_CAPTURE)
        },
    ];

    let amend = states_at(&store, &fixture, amended, &candidates);
    eprintln!("HEAD at the commit amended: {amend:?}");
    let older = states_at(&store, &fixture, base, &candidates);
    eprintln!("HEAD at a commit older than the rule: {older:?}");

    // A second repository that holds the default branch and the rebased change, and never held the feature branch.
    let clone = init_repo(clone_dir.path());
    let clone_base = commit_snapshot(&clone.repo, "main", &[], &[one], "base", 1);
    let clone_tip = commit_snapshot(&clone.repo, "main", &[clone_base], &[two], "advance", 4);
    let clone_rebased = commit_snapshot(&clone.repo, "main", &[clone_tip], &[two, rule], "said", 6);
    assert_eq!((clone_base, clone_rebased), (base, rebased));
    let elsewhere = states_at(&store, &clone, clone_rebased, &candidates);
    eprintln!("HEAD at the rebased change in a clone without the branch: {elsewhere:?}");

    assert_eq!(amend, [Historical, Current]);
    assert_eq!(older, [Historical, Historical]);
    assert_eq!(elsewhere, [Uncertain, Current]);
}

/// A timing, not a check of behavior: one evaluation over 300 memories, each anchored at its own commit of one line of
/// 300 commits, with a new engine and with the engine that has seen the checkout once.
#[test]
fn the_time_of_one_evaluation_over_three_hundred_anchors() {
    let store_dir = tempfile::tempdir().unwrap();
    let repo_dir = tempfile::tempdir().unwrap();
    let fixture = init_repo(repo_dir.path());
    let repo = &fixture.repo;
    let mut commits = Vec::new();
    for index in 0..300 {
        let text = format!("v{index}\n");
        let parents: Vec<_> = commits.last().copied().into_iter().collect();
        let seconds = 1 + index as i64;
        commits.push(commit_snapshot(
            repo,
            "main",
            &parents,
            &[("f.txt", &text)],
            "work",
            seconds,
        ));
    }
    let tip = *commits.last().unwrap();
    let apart = commit_snapshot(repo, "apart", &[], &[("z.txt", "apart\n")], "apart", 999);
    let ids: Vec<String> = (0..commits.len())
        .map(|index| format!("rule-{index}"))
        .collect();
    let names: Vec<&str> = ids.iter().map(String::as_str).collect();
    let store = store_with(store_dir.path(), &names);
    let bare: Vec<ApplicabilityCandidate> = (commits.iter().zip(&ids))
        .map(|(commit, id)| ApplicabilityCandidate {
            anchor: Some(as_the_daemon_writes_it(
                &format!("a-{id}"),
                commit.to_string(),
            )),
            ..candidate(id)
        })
        .collect();
    let captured: Vec<ApplicabilityCandidate> = (commits.iter().zip(&ids))
        .map(|(commit, id)| ApplicabilityCandidate {
            anchor: Some(reachable_anchor(&fixture, &format!("c-{id}"), *commit)),
            ..candidate(id)
        })
        .collect();
    let query = QueryContext::default();
    let scope = ScopeMatchContext::new();
    for (form, candidates) in [
        ("as capture writes it", &bare),
        ("with captures", &captured),
    ] {
        for (place, head) in [("the line's tip", tip), ("a root apart", apart)] {
            set_head_detached(repo, head);
            materialize(repo, head);
            let mut cold = Vec::new();
            let mut warm = Vec::new();
            let mut current = 0;
            let mut graph = 0;
            for _ in 0..5 {
                let engine = ApplicabilityEngine::new();
                for times in [&mut cold, &mut warm] {
                    let request = ApplicabilityRequest {
                        checkout_path: repo_dir.path(),
                        query: &query,
                        scope_context: &scope,
                        candidates,
                        actor: "h380",
                        observed_at: 42,
                    };
                    let begun = std::time::Instant::now();
                    let report = engine
                        .evaluate(&store, &request, &EvalBudget::unbounded())
                        .unwrap();
                    times.push(begun.elapsed());
                    current = report.auto_injectable().count();
                    graph = graph.max(report.stats.graph_operations);
                }
            }
            cold.sort();
            warm.sort();
            eprintln!(
                "300 anchors {form}, HEAD at {place}: {current} current; new engine {:?} to {:?}, median {:?}; \
                 second call {:?} to {:?}, median {:?}; graph operations at most {graph}",
                cold[0], cold[4], cold[2], warm[0], warm[4], warm[2]
            );
        }
    }
}

/// A timing, not a check of behavior: the checkout snapshot that every evaluation takes first, of the repository that
/// `H380_CHECKOUT` names. It runs nothing where the variable is unset.
#[test]
fn the_time_of_one_snapshot_of_a_named_checkout() {
    let Some(root) = std::env::var_os("H380_CHECKOUT") else {
        return;
    };
    let root = std::path::PathBuf::from(root);
    let mut times = Vec::new();
    let mut dirty = 0;
    for _ in 0..5 {
        let begun = std::time::Instant::now();
        let snapshot = kernel::applicability::snapshot_checkout(&root, &EvalBudget::unbounded())
            .expect("the checkout is read");
        times.push(begun.elapsed());
        dirty = snapshot.dirty_entries().len();
    }
    eprintln!(
        "five snapshots of {}: {:?}; {dirty} dirty entries",
        root.display(),
        times
    );
}

/// A timing, not a check of behavior: what the commit's capture would cost the daemon's capture at its freeze, over
/// the newest commits of the repository that `H380_CHECKOUT` names, HEAD first and then every parent it reaches. It
/// runs nothing where the variable is unset.
#[test]
fn the_time_and_size_of_a_commits_capture_in_a_named_repository() {
    let Some(root) = std::env::var_os("H380_CHECKOUT") else {
        return;
    };
    let repo = gix::open_opts(
        std::path::PathBuf::from(root),
        gix::open::Options::isolated(),
    )
    .expect("the repository opens");
    let mut queue = vec![repo.head_id().expect("HEAD names a commit").detach()];
    let mut seen = std::collections::BTreeSet::new();
    let (mut plain, mut merges) = (Vec::new(), Vec::new());
    while let Some(oid) = queue.pop() {
        if seen.len() == 60 || !seen.insert(oid) {
            continue;
        }
        let parents: Vec<_> = repo
            .find_commit(oid)
            .expect("the commit is read")
            .parent_ids()
            .map(|id| id.detach())
            .collect();
        let begun = std::time::Instant::now();
        let capture = kernel::applicability::capture_anchor_representation(
            &repo,
            oid,
            &EvalBudget::unbounded(),
        )
        .expect("the capture builds");
        let took = begun.elapsed();
        let bytes = kernel::encode_anchor_captures(&[capture]).len();
        if parents.len() > 1 {
            merges.push((took, bytes));
        } else {
            plain.push((took, bytes));
        }
        queue.extend(parents);
    }
    for (kind, mut rows) in [("of one parent", plain), ("merges", merges)] {
        rows.sort();
        let Some((least, _)) = rows.first().copied() else {
            continue;
        };
        let (most, _) = rows[rows.len() - 1];
        let (median, _) = rows[rows.len() / 2];
        let mut sizes: Vec<usize> = rows.iter().map(|(_, bytes)| *bytes).collect();
        sizes.sort_unstable();
        eprintln!(
            "{} commits {kind}: capture {least:?} to {most:?}, median {median:?}; payload {} to {} bytes, median {}",
            rows.len(),
            sizes[0],
            sizes[sizes.len() - 1],
            sizes[sizes.len() / 2]
        );
    }
}
