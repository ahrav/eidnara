OUTSIDE explore: capture stores with every memory the commit that HEAD named, and the shipped daemon holds nothing that reads it; what the unshipped engine would answer for that anchor

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h380 (explore, system), statement O3.1, host x86_64, default branch at `7230f25668`, binary sha256 `e3a0c586…a589` (the build and the method: `OUTSIDE-explore-linker-census.md`). The write is shipped and its reader is not. The tracker knows the first half: the open specification #1130 says in its note K3 "Anchors written here are write-only until #657 lands; the engine is exercised by Kernel tests", and #657 ("RP2.4: Deliver applicable claims through supported host paths", open, last changed on 16 September) is the ticket that would load the engine. Neither the README, `docs/DECISIONS.md` nor `docs/ROADMAP.md` says it. What no ticket has is the engine's answer for that anchor over the histories a repository goes through: #1135 resolved its question OQ2-9 as "no capture payload; revisit with #657 evidence", and its exit gate asked the engine for `Current` "at the anchored HEAD and after one descendant commit" alone. The table below is that evidence.

**What I saw.**

1. *The write is shipped.* `write_captured_memories` (`crates/daemon/src/memory_capture.rs:8292`) takes `cite::anchor_spec(job, &output.head)` (`:8333`), gives its id to every memory of the job (`anchor_id: anchor_id.clone()`, `:8630`) and inserts the row with the job's first decision (`envelope.insert_anchor(spec)`, `:8560`). `anchor_spec` (`crates/daemon/src/memory_capture/cite.rs:401` to `:421`) is, in its own words, "The job's `reachable_from` anchor at its frozen HEAD": `AnchorValue::ReachableFrom { oid, captures: Vec::new() }`, where `oid` is the commit that HEAD named when the extraction's answer was frozen into the job's plan (`observe_head`, called at `memory_capture/native.rs:2421`: "One read per submission, so every plan it freezes names one HEAD"). The tree's own test holds the write: `one_job_and_plan_always_write_the_same_anchor_and_decision_rows` (`memory_capture.rs:17374`, "one anchor shared by the job's decisions"). Both functions are in the binary (`daemon::memory_capture::cite::anchor_spec`, `<kernel::envelope::Envelope>::insert_anchor`). A memory that the memory tool, a statement or the gateway's `write` makes has `anchor_id: None` (`:4454`, `:7328`, `:7352`, `:8852`).

2. *No reader of it is shipped.* The Kernel's reader of anchors is the applicability engine, `crates/kernel/src/applicability/` (7,192 lines): it takes a checkout and answers `Current`, `Historical`, `OutOfScope`, `Uncertain`, `DirtyTreeUncertain`, `Stale` or `LifecycleInvalidated` for each object, and its "auto-injection view" is "current only". Of its 207 own functions the binary holds 10: the nine methods of `EvalBudget`, a deadline type that lives in that module, and `anchor_row_exceeds_bounds`. Counted in the lists of the census (`grep -c` over `kernel-functions.txt` and over the binary's functions):

```
ResolutionLadder: rlib(kernel)=21 binary=0
resolve_commit: rlib(kernel)=1 binary=0
snapshot_checkout: rlib(kernel)=1 binary=0
ApplicabilityEngine: rlib(kernel)=10 binary=0
evaluate_non_git: rlib(kernel)=1 binary=0
anchor::holds: rlib(kernel)=1 binary=0
```

   The one graph oracle in the binary is `<kernel::scope::UnknownGraph as kernel::scope::GraphOracle>::is_ancestor_or_equal`. Two statements of production code read the table `anchors`: `anchored_commit` (`crates/kernel/src/envelope.rs:922`), which the erase uses to find a record's attestation (`kernel_routes/erase.rs:175`), and `anchor_condition` (`crates/kernel/src/anchor_write.rs:523`), which the attestation verifier uses to learn at which commit to read a document (`attestation_verifier/attest.rs:683`, `classify.rs:353`). The reads that serve memory (`visible_as_of_in_scope` and its siblings in `crates/kernel/src/admission.rs`, called from `kernel_routes/read.rs`) select no anchor: `admission.rs` names `anchor_id` once outside its tests, to count a row's bytes (`:3752`). So no run of the daemon can ask whether the checkout it works in still holds the commit that a memory names.

3. *The engine is tested as if it ran.* `crates/kernel/tests/kernel_applicability_engine.rs` (71 tests, 4,169 lines), `kernel_applicability_acceptance.rs` (4, 433), `kernel_applicability_identities.rs` (5, 179), `kernel_anchor_resolution.rs` (31, 1,524) and the proof obligation O3, "git-branch applicability" (`kernel_proofs/obligations/o3_branch.rs`, 2, 227): 113 tests and 6,532 lines on code that the product does not run.

4. *A second mechanism for the same end is shipped and empty.* `crates/daemon/src/attestation_verifier/applicability.rs` (177 lines): "an attestation stops standing for its document once source capture republishes the document with other bytes". It runs under the user's `verifier.enabled`, and `docs/memory-reviewer-operations.md:550` says of it: "The verifiable population is empty at landing. No production decision writer cites `repository_documents` evidence".

5. *What stands in their place.* In the product a rule is stale because a person, an agent or the review marked it (README: "Mark it as stale to end that", "A rule marked stale leaves the block"). The README has no sentence on what a change of branch, a rebase or a revert does to a rule, so no sentence of the documents is contradicted here.

**The measurement: what the engine would answer for the anchor as capture writes it.** `crates/kernel/tests/h380_capture_anchor_under_the_engine.rs` on `eid-outside/eid-1/outside-h380-system` (commit `5f911d7981`) builds one repository with the Kernel's own fixture kit and gives `ApplicabilityEngine::evaluate` three anchors at seven checkouts: the row that capture writes (`reachable_from`, no payload), the row that the engine's fixtures write (with the commit's capture, `reachable_anchor`), and capture's row for a commit that the repository does not hold. The expected states were worked by hand from the states' definitions before the run, and the run met all 21. Command and output, word for word:

```
cargo test --locked -p kernel --features test-support --test h380_capture_anchor_under_the_engine -- --nocapture
HEAD at the commit itself: [Current, Current, Uncertain]; the engine would inject ["said-here", "said-here-captured"]
HEAD at a later commit of the branch: [Current, Current, Uncertain]; the engine would inject ["said-here", "said-here-captured"]
HEAD at another branch: [Historical, Historical, Uncertain]; the engine would inject []
HEAD at a merge of the branch: [Current, Current, Uncertain]; the engine would inject ["said-here", "said-here-captured"]
HEAD at the change rebased: [Historical, Current, Uncertain]; the engine would inject ["said-here-captured"]
HEAD at the branch squashed: [Historical, Historical, Uncertain]; the engine would inject []
HEAD at the change reverted on the branch: [Current, Current, Uncertain]; the engine would inject ["said-here", "said-here-captured"]
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
```

| HEAD at | capture's anchor | with the commit's capture | a commit not held |
| --- | --- | --- | --- |
| the commit itself | Current | Current | Uncertain |
| a later commit of the branch | Current | Current | Uncertain |
| another branch | Historical | Historical | Uncertain |
| a merge of the branch | Current | Current | Uncertain |
| the change rebased | Historical | Current | Uncertain |
| the branch squashed | Historical | Historical | Uncertain |
| the change reverted on the branch | Current | Current | Uncertain |

Read against the product, which serves the memory in every cell, since it reads no anchor:

- The engine over today's anchors would withhold a rule at three of these seven checkouts (another branch, a rebase, a squash) and in every checkout that lacks the commit, as a second clone that never fetched the branch. A rule said on a feature branch of more than one commit that is merged by squash would be `Historical` on the default branch for good; the fixture squashes two commits into one. The replay of the captured conventions (ROADMAP, "After the MVP") counts rules that reach a later session's first request; I did not run it, and by this table a switch-on of the engine as built would lose every rule whose branch was squashed or rebased.
- The capture that the engine needs for a rebase is not written: `captures: Vec::new()` (`cite.rs:418`). With it the rebase is `Current`; the squash and the other branch stay `Historical`.
- A revert on the branch is `Current` under either form: `reachable_from` cannot see that a change was taken back.

**What I would change.** The table is for #657 and for the question that #1135 left open, and it says that the pair as built cannot be switched on as it stands:

1. A squash of a branch of more than one commit ends a rule under either form of the anchor, and neither #1130 nor #657 names the case (#1130's story 2 wants "a memory about code the repository has since rewritten" labeled `Historical`; a branch merged by squash is not rewritten code). Before any reader withholds on this anchor, the condition needs a second leg: the patch found again in a commit of another shape, or the branch's merge base.
2. A rebase ends a rule under the anchor as capture writes it, and not with the commit's capture. So OQ2-9 has its evidence: #657 needs the capture payload, which costs capture one diff of the commit at the freeze (`anchor_spec` reads one object today).
3. Until #657 lands, the anchor is provenance and nothing else. One line where `anchor_spec` stands, and one in `docs/DECISIONS.md`, would say what the tracker's note K3 says; the README could say in a sentence that a rule is served on every branch. The row costs one `anchors` row and one `object_registry` row for each capture job whose HEAD is a commit, and its two readers (the erase, the verifier) use the commit as an address.

**For the statement.** O3.1 names provenance and the reach of supersession. The provenance is stored (the commit). Whether the statement counts the repository's history as a source is the lead's to rule; if it does, this is a case in which a supersession at the source (a rebase, a revert, a branch left behind) reaches nothing derived from it, and the reader built for it is in no shipped binary.

**Limits.** The engine was run on fixture histories of eight commits, once, on one host; the product's side of the table is read from the binary's symbol table and from the two statements that read `anchors`, and no session was run. Nearest earlier bet: h206 (use, usability), which walked a person's branch switches; this finding is the mechanism under it and the engine's answer.
