OUTSIDE explore: addendum to the unshipped ends: what their tests cost, what the run has paid for them so far, and a third thing that is written for a reader not shipped

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h380 (explore, system), statement O3.1, host x86_64. It adds three things to `OUTSIDE-explore-unshipped-ends.md`: the time of the tests on code that the product cannot run, of which that request says "I did not time them"; what the run has paid for these parts so far; and the alignment projection.

**The run.** `cargo test --locked -p kernel --features test-support` at `1b2c0d7ed0` (the default branch's `7230f25668` with this seat's two test files), once, on this host (96 cores, the checkout on an NVMe disk), in the unoptimized test profile: 65 test binaries (one of them this seat's own, 4 tests, 3.00 s), 1,497 tests, none failed; 3 min 32 s of wall time behind an 11 s build, and 210.62 s summed over the binaries' own "finished in" lines. The table by binary stands in `~/research/outside/kernel-suite/kernel-suite-times.tsv`.

**What I saw.** The eight binaries whose subject the shipped daemon does not hold:

| Test binary | Tests | Seconds | Subject |
| --- | --- | --- | --- |
| `kernel_applicability_engine` | 71 | 3.58 | the applicability engine |
| `kernel_checkout_snapshot` | 31 | 2.27 | `snapshot_checkout`, the engine's first step |
| `kernel_read_repair` | 39 | 1.85 | the engine's read repair |
| `kernel_backup` | 55 | 1.08 | `backup` and `restore` (the resume of a restore is shipped) |
| `kernel_anchor_resolution` | 31 | 0.76 | `ResolutionLadder` |
| `kernel_deletion` | 32 | 0.61 | `delete_artifact` |
| `kernel_applicability_acceptance` | 4 | 0.37 | the engine, end to end |
| `kernel_applicability_identities` | 5 | 0.04 | the engine's identities |

Together 268 of the 1,497 tests (18 of 100) and 10.56 of the 210.62 seconds (5 of 100). The proof obligations O3 and O6, 4 tests, run inside `kernel_proofs` (50 tests, 18.86 s) and are not split out here.

**What it means.** Time is no reason to rule on these parts either way: they cost the suite ten seconds. The count is the cost: nearly a fifth of the Kernel's tests keep code right that no run of the product reaches, and each change near them pays its review on them, as #1722 did.

**What these parts have cost the run so far**, counted from the default branch's history. `~/research/outside/linker-census/spend.sh` (55 lines of shell, 10 s) takes each of the 274 pull requests that the default branch merged from `eid/eid-1/` since 20 December, up to `7230f25668`, reads its hunks in `crates/*/src` outside test files with git's own function line for Rust in the hunk header, and sorts each hunk by whether the binary holds a function of that name in that crate. 188 of the 274 have such hunks. In the seven crates that make the daemon (daemon, kernel, memory_store, retrieval, host_runtime, storage, context_core): 4,174 hunks stand in functions that the binary holds, 107 in functions whose name only unlinked functions bear, 2,841 in functions that the plain build does not have (tests inside source files, and functions gone or new since), and 1,381 in no function. Of the 107, 36 hunks in seven pull requests stand in the parts named here:

| Pull request | Hunks | File |
| --- | --- | --- |
| #1456 | 3 | `crates/kernel/src/backup.rs` |
| #1519 | 6 and 2 | `cas/deletion.rs`, `applicability/repair.rs` |
| #1558 | 2 | `cas/deletion.rs` |
| #1627 | 5 and 8 | `cas/deletion.rs`, `backup.rs` |
| #1719 | 3 | `cas/deletion.rs` |
| #1724 | 6 | `backup.rs` (the cure of #1722) |
| #2220 | 1 | `cas/deletion.rs` |

A pull request is here the merge that carried a hunk to the default branch, and a stacked branch carries its base's: the thirteen of #1627 were written for #1577, the record of acknowledged commits, which the deletion and the backup take part in. The other 71 are mostly wrappers whose siblings are in the binary (`visible_chunk_as_of_in_scope` 7, `outbox_lag_excluding` 4) and the Memory Store's declaration of row ends itself (`rows`, 10), which no binary needs. So the run has paid little for the unshipped parts: seven of 274 merged pull requests and 36 of 4,281 function hunks, under one in a hundred. The cost that the count of tests shows is the standing one, and the cost of a ruling that waits is small so far.

**A third thing that is written for a reader not shipped**, beside the anchor and the deletion's consumer half: the Kernel's alignment projection. Every commit that inserts, corrects or retires a decision, or corrects or retires an observation, rebuilds it inside its own transaction (`crates/kernel/src/envelope.rs:2375` to `:2379`, the kinds at `:2392`), and its read, `KernelStore::alignment_as_of` (`crates/kernel/src/slice/alignment.rs:94`), is not linked. The derivation reads one kind of dependency, `implements` (`alignment.rs:21`), and no code of the daemon writes that kind (its own dependencies are `classifies`, `crates/daemon/src/lib.rs:18307`; a wire client's `insert_observation` may name any kind, `kernel_routes/commit.rs:421`), so in a store of this build the projection is empty. What each such commit still pays is one read of the tip, one read of `observation_dependencies` by kind, which has no index on the kind, one delete and one write of the projection's state row. I did not time it; an earlier change already keeps it from loading every decision (`alignment.rs`, "a store with no alignment dependency loads no decision at all").

The prototype names the two pairs that are plain: `crates/daemon/tests/shipped_ends.rs` gained a third test at `5edce190f3`, `what_the_daemon_writes_for_a_reader_that_it_does_not_ship_is_named`, which holds the anchor's writer with the engine and the projection's rebuild with its read, and fails when either side of a pair changes ("test result: ok. 3 passed", 8.61 s). The change that gives the engine its first caller, #657's, then has to read the anchor's row again.

**Limits.** One run, so no spread; the unoptimized profile; the daemon's twelve tests of the git publisher and reconciler were not timed.
