OUTSIDE explore: addendum to the table: the run for its one empty cell, and the tests of the linked ends run on this host

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h380 (explore, system), statement O3.1, host x86_64. It adds to `OUTSIDE-explore-table.md`, which the lead took as it stood at 23:41 UTC and which says of the class `git_commits` "there is no row whose end a run could show, and I ran none". The bet promised a run for each cell that the daemon does not call, so here is the one that can be made: not of the product, which publishes no commit, but of the state that a change would leave which gave the publisher a caller and the reconciler none.

**The run.** `crates/daemon/tests/git_reconcile.rs` on `eid-outside/eid-1/outside-h380-system` (commit `cff0039541`) gained one test that uses the file's own fixtures, `h380_a_commit_that_an_amend_dropped_stays_live_until_the_reconciler_runs`: two commits are published with the publisher that tests alone call; the second is amended, so that no ref reaches it; then the Kernel passes that the daemon's maintenance runs every 30 seconds (`expire_harness_captures`, `expire_local_file_captures`, `expire_use_outcomes`, `run_staging_maintenance`, as `memory_reviewer/lifecycle.rs:405` calls them) run once with the clock a year on; then the live commits are read through the Kernel's export under a new hold, which is the snapshot page that a rebuild of the index reads; then the reconciler runs, and they are read again. Command and output, word for word:

```
cargo test --locked -p daemon --test git_reconcile h380 -- --nocapture
a year on: CaptureExpiry { retired: 0, retained: 0 }; CaptureExpiry { retired: 0, retained: 0 }; UseOutcomeExpiry { retired: 0, cited: 0 }; StagingMaintenanceResult { abandoned_runs: 0, deleted_runs: 0, artifact_gc: ArtifactGcResult { reclaimed_objects: 0, reclaimed_bytes: 0, failed_candidates: 0, withheld_for_replay: 0 } }
live commits behind the daemon's passes: {"3debdb9607d131e0b12eed3f7e8afcdef84b2928", "980f689f358c7ae75bd52ce6a82b198b59b869f4"}
the reconciler: ReconcileReport { snapshot: 5, retained: 2, reachable: Some(2), preserved: 1, retired: 1, end: Complete }
live commits behind the reconciler: {"3debdb9607d131e0b12eed3f7e8afcdef84b2928"}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; finished in 0.16s
```

**What it shows.** Behind the amend, a year of the passes that the daemon runs retires nothing of the class, since a commit's evidence is `canonical` and has no age, and the page that a rebuild reads lists the dropped commit beside the kept one: 2 live commits, of which 1 has no ref. The reconciler retires exactly that one. So the cell is what the table says: the class has one end, and tests alone call it. The other ends of the table do not reach a commit by their own rule: a session's deletion takes the session's messages and tool results (`source_capture.rs:1815`), and an erase takes what was published from a decision's text.

**For the ticket that would feed the class.** The test of `OUTSIDE-explore-linker-census.md` fails a class that is published while nothing linked ends it, so that change cannot land with the reconciler uncalled and the table unchanged.

**The linked ends, by the tree's own tests on this host.** The table says of the five classes that the daemon feeds "I ran none of these ends". I have since run the tests that the tickets wrote for them, at the branch's head (the default branch's `7230f25668` with this seat's test files and records and no change of production code), once each:

| Command | Result, word for word | What of the table it drives |
| --- | --- | --- |
| `cargo test --locked -p daemon --lib -- source_capture` | "154 passed; 0 failed; 1 ignored", 15.62 s | a document changed, gone, off the list and under another repository identity (`a_configured_document_is_one_lineage_whose_edits_supersede_and_removal_retires`, `a_missing_document_retires_only_the_captures_own_lineage`, `a_document_taken_off_the_list_retires_with_its_evidence`, `a_changed_repository_identity_retires_the_earlier_rows_evidence`); a session's deletion (`session_delete_retires_captured_sources_and_a_retry_recovers_a_stop_between_stores`); expiry and citation (`cited_capture_evidence_survives_expiry_and_refuses_retirement`) |
| `cargo test --locked -p daemon --test claim_sources` | "47 passed; 0 failed; 1 ignored", 5.67 s | the two claim classes: `correction_retirement_and_replay_cannot_resurrect_stale_rows`, `merge_retires_every_predecessor_before_publishing_the_successor`, `an_overwritten_text_retires_descriptors`; and `approval_revocation_retires_descriptors`, the branch whose one producer the binary does not hold |
| `cargo test --locked -p daemon --test workspace_lifecycle` | "193 passed; 0 failed; 0 ignored", 103.10 s | the erase and the delete (`claims::an_erase_removes_what_the_claim_materializer_published`, `claims::an_artifact_that_other_live_evidence_names_stays_and_the_erase_is_done`) |
| `cargo test --locked -p kernel --features test-support` | 65 binaries, 1,497 tests, none failed | the Kernel's side: a newer revision ends its predecessor, and the 30 days of a harness capture |

So for the five classes each end of the table is in the binary and its tests pass on this host. That is the tickets' evidence run again, not a run of the installed product: no harness, no session and no index of a real store stood behind it.

**Limits.** A fixture of three commits, one run; the session's deletion and the erase were not run against a commit, since both select by a session or by a decision; no index was built, the snapshot page that feeds it was read.
