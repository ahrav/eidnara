OUTSIDE explore: addendum to the capture anchor: three further histories, the time of an evaluation, and what the request gained behind 23:41

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h380 (explore, system), statement O3.1, host x86_64. It adds to `OUTSIDE-explore-capture-anchor.md`, which the lead took as it stood at 23:41 UTC. Branch `eid-outside/eid-1/outside-h380-system`, commit `4cac1bce8c`, file `crates/kernel/tests/h380_capture_anchor_under_the_engine.rs` (five tests; `cargo fmt --check`, `clippy --all-features -D warnings` on the target and `scripts/forbid-comment-markers.sh` pass).

**What the request gained behind 23:41** (the file as it stands since 23:46 holds it): the tracker knows that the anchor is write-only. The open specification #1130 says in its note K3 "Anchors written here are write-only until #657 lands; the engine is exercised by Kernel tests", and #657 ("RP2.4: Deliver applicable claims through supported host paths", open, last changed on 16 September) is the ticket that would load the engine. #1135 resolved its question OQ2-9 as "no capture payload; revisit with #657 evidence", and its exit gate asked the engine for `Current` "at the anchored HEAD and after one descendant commit" alone. So the finding's news is the table, and its "What I would change" is written for #657 and OQ2-9: a squash of a branch of more than one commit ends a rule under either form of the anchor, which neither #1130 nor #657 names; a rebase ends it under the anchor as capture writes it and not with the commit's capture.

**Three further histories**, hand-worked before the run as the first seven, and met (test `the_capture_anchor_behind_an_amend_at_an_older_commit_and_in_a_clone_without_the_branch`). Output, word for word:

```
HEAD at the commit amended: [Historical, Current]
HEAD at a commit older than the rule: [Historical, Historical]
HEAD at the rebased change in a clone without the branch: [Uncertain, Current]
```

| HEAD at | capture's anchor | with the commit's capture |
| --- | --- | --- |
| the commit amended (the same change, another message and time) | Historical | Current |
| a commit of the default branch older than the rule | Historical | Historical |
| the rebased change, in a second repository that never held the branch | Uncertain | Current |

So of ten ordinary states of a repository, the anchor as capture writes it keeps a rule in four (the commit itself, a later commit, a merge, a revert on the branch) and withholds it in six; with the commit's capture the engine keeps it in seven and withholds it in three (another branch, a squash of two commits, a commit older than the rule), of which the last is the one in which withholding is plainly right: the checkout stands before the rule.

**The time of an evaluation**, to say whether time stands in #657's way. Test `the_time_of_one_evaluation_over_three_hundred_anchors`: 300 memories, each anchored at its own commit of one line of 300 commits, one `ApplicabilityEngine::evaluate` with a new engine and a second call on the same engine, five runs of each, in the release profile (`cargo test --release --locked -p kernel --features test-support --test h380_capture_anchor_under_the_engine -- --nocapture --test-threads=1 the_time_of_one_evaluation`). Output, word for word:

```
300 anchors as capture writes it, HEAD at the line's tip: 300 current; new engine 11.810039ms to 14.667851ms, median 12.15138ms; second call 1.951644ms to 2.281597ms, median 2.198137ms; graph operations at most 299
300 anchors as capture writes it, HEAD at a root apart: 0 current; new engine 10.69685ms to 14.361546ms, median 11.336924ms; second call 1.42491ms to 1.596042ms, median 1.473791ms; graph operations at most 300
300 anchors with captures, HEAD at the line's tip: 300 current; new engine 12.320172ms to 12.708454ms, median 12.338021ms; second call 2.032145ms to 2.186407ms, median 2.121016ms; graph operations at most 299
300 anchors with captures, HEAD at a root apart: 0 current; new engine 11.555386ms to 12.420344ms, median 11.609355ms; second call 1.45693ms to 1.682602ms, median 1.493011ms; graph operations at most 901
```

In the unoptimized test profile the same four rows read 66.6, 50.9, 71.7 and 66.8 ms for a new engine and 15.4, 6.1, 15.5 and 6.6 ms for the second call (medians of five). The spread of the same build against itself is in the rows: at most 3.7 ms between the fastest and the slowest of five on a new engine, 0.33 ms on the second call. The fixture's worktree is one file, so the checkout snapshot that each evaluation takes first costs next to nothing there. On a checkout of real size it is the larger part: test `the_time_of_one_snapshot_of_a_named_checkout`, with `H380_CHECKOUT=/data/tsw/checkout` (this repository, 4,478 tracked files, on an NVMe disk with its files in the page cache), release profile:

```
five snapshots of /data/tsw/checkout: [12.173601ms, 11.391686ms, 11.795719ms, 11.768848ms, 11.772499ms]; 1 dirty entries
```

So a pass that asked the engine about 300 rules would pay some 12 ms for the snapshot and 12 ms for the first evaluation, and 2 ms for each later one, on this host. Against the first pass's read budget of 1,000 ms (`docs/ROADMAP.md`, "inside its 1,000 ms budget") time is not what stands in #657's way; the anchor's fit is.

**What the commit's capture would cost capture**, the other half of OQ2-9's evidence. Test `the_time_and_size_of_a_commits_capture_in_a_named_repository` (commit `4cac1bce8c`) runs `capture_anchor_representation`, the function that builds what an anchor's payload would hold, once over each of the 60 newest commits that HEAD of this repository reaches, in the release profile, with `H380_CHECKOUT=/data/tsw/checkout`. Output, word for word:

```
34 commits of one parent: capture 248.182µs to 8.821126ms, median 999.877µs; payload 315 to 716 bytes, median 365
26 commits merges: capture 13.92µs to 40.281µs, median 29.3µs; payload 198 to 198 bytes, median 198
```

So the payload would cost a capture job about a millisecond at its freeze (9 ms for the largest of these commits) and some 400 bytes in its anchor row, once for each job. One thing the table of states does not show: a merge commit's capture holds no patch ("absent for merge commits", `crates/kernel/src/applicability/resolve.rs:901`), and 26 of these 60 commits are merges, the default branch's tip among them. A rule read while HEAD names a merge would have the tree's identity alone to be found again by.

**Limits.** The timings are of this host (96 cores, the checkout and the fixtures on an NVMe disk, their files in the page cache), one build, five runs each, and of histories that are one straight line; a repository on a slow disk, a cold cache, a dirty tree of thousands of paths and a history with many merges were not run, and the patch search behind a capture reads at most a window of commits that I did not vary. The ten states are fixtures of at most eight commits. No session was run.
