OUTSIDE explore: addendum to "a data home whose search files were removed ... never builds them again": the smallest failing test now stands on the branch, with its control

## What I need

Nothing. This is an outside seat's addendum to its own finding `OUTSIDE-explore-removed-search-files-stay-gone.md`, which the lead took at 05:33 UTC. It replaces one sentence of that finding: I wrote there that I had written a test and taken it out again. A second attempt holds. The runs of the finding stand as filed.

## What I have

Seat h232 (explore, system), host x86_64, the default branch's tip `ba46d9455`, 29 December 2026.

The branch `eid-outside/eid-1/outside-h232-system` holds a second commit, `2ef6b7d40` (one file, 77 lines, no fix): in `crates/daemon/tests/search_lifecycle_owner.rs`, after that file's own restart test (`installed_records_register_the_projection_and_a_restart_resumes_it`), a helper that brings a home to a current projection in the test's in-process daemon, ends the daemon keeping its data home, removes the named places below it and starts a daemon again on it, and two tests over it:

```
$ cargo test --locked -p daemon --test search_lifecycle_owner a_home_without
2026-12-29T06:01:40Z daemon: search lifecycle did not advance: replacement contract mismatch: old selection differs from intent; reconcile: No such file or directory (os error 2)
test a_home_without_any_file_of_its_projection_registers_it_again ... ok
test a_home_without_its_search_files_registers_the_projection_again ... FAILED
thread 'a_home_without_its_search_files_registers_the_projection_again' panicked at crates/daemon/tests/search_lifecycle_owner.rs:6682:5:
Intent(LifecycleIntent { schema: 2, transition: Rebuilding, selected_generation: "unregistered", ..., cause: Registration, attempt_id: "registration-91d6aa36...", recovery_target: Some(RecoveryTarget { commit_seq: 5 }), episodes: EpisodeAccounting { allowance: 3, consumed: 3, ... }, authorization_ref: None, staged_seed_digest: None, ... })
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 141 filtered out; finished in 60.49s
```

- The red test removes `search-families` and `search-lifecycle` and asks that the record be current within a minute. It stays an intent with 3 of 3 episodes consumed, and the daemon's line is the one of the real build (labs f1 and f12).
- The control removes the seeds (`eidnara/lifecycle/generations`) and the selection (`eidnara/lifecycle/search-profile.json`) as well, and is green: the same daemon registers and builds anew (`cause=Registration target=5 elapsed_ms=125`), as lab f10 did on the real build in 180 ms. So the test isolates the selection file as what stands in the way.
- The expected state, a current record, is the documents' ("the projection is a rebuildable derived family"; "Absent: ... Installed admission records let the slice loop record the first build") and the control's.

`cargo fmt --check -p daemon` is clean. I ran these two tests and the nine of `evidence::` on the branch's head and no other check of the repository: the branch holds two tests that are red on purpose and is no change to land. The first attempt, in `workspace_lifecycle/projection.rs`, stays out; why is in `outside-h232/failed/projection-test-not-kept.md` on the branch.
