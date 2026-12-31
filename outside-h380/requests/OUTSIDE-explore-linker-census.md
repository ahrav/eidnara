OUTSIDE explore: which code of the tree the shipped daemon holds, read from its symbol table, and a test that holds the declared ends to it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h380 (explore, system), statement O3.1, host x86_64, default branch at `7230f25668`. A measurement that no ticket and no earlier seat took, and a prototype that rests on it.

**The idea.** The tree declares what ends its durable rows (`crates/memory-store/src/row_ends.rs`, each end named by its function) and proves the Kernel's ends in tests, and nothing follows a name to the binary that ships: `row_ends.rs:4` says so itself ("The other ends, and the Kernel's tables, are names that no test follows"). The linker already holds the answer. It keeps a function in `eidnara-host` only where the binary's entry reaches it, so the binary's symbol table says, for every function of the workspace, whether any run of the daemon can reach it. Unoptimized workspace crates inline nothing (`Cargo.toml` sets `opt-level` for seven dependencies and for no workspace crate), so in the debug build a missing symbol is a function that the daemon cannot call.

**The run.** `cargo build --locked -p daemon --bin eidnara-host` (the payload's command, `scripts/build-host-payload.ts:570`, without `--release`), then for each workspace crate the functions of its rlib, as cargo names the rlib that this build links, against `nm --defined-only -C target/debug/eidnara-host`. The script is `~/research/outside/linker-census/census.sh` (29 lines of shell), its lists stand in `~/research/outside/linker-census/run/`, and it takes 5.2 s behind the build. Binary sha256 `e3a0c5864a96bf2086e8f6d6db8668b2b6fed1a7041ed2ed9304b40d90c6a589`. Its summary, word for word:

```
daemon: 8451 functions, 749 not linked; without trait impls 5615, 405 not linked
kernel: 2152 functions, 587 not linked; without trait impls 1566, 387 not linked
memory_store: 1301 functions, 73 not linked; without trait impls 749, 55 not linked
retrieval: 759 functions, 259 not linked; without trait impls 460, 102 not linked
host_runtime: 1974 functions, 131 not linked; without trait impls 1419, 57 not linked
shm_transport: 402 functions, 126 not linked; without trait impls 309, 86 not linked
portable_contract: 369 functions, 189 not linked; without trait impls 191, 92 not linked
portable_gateway: 190 functions, 5 not linked; without trait impls 148, 3 not linked
storage: 148 functions, 3 not linked; without trait impls 103, 3 not linked
context_core: 113 functions, 5 not linked; without trait impls 101, 5 not linked
secret_scanner: 254 functions, 6 not linked; without trait impls 200, 3 not linked
```

"Functions" are the crate's own symbols with closures left out; "without trait impls" leaves out `<T as Trait>::f`, where an unused `Display` or `From` counts for little. A quarter of the Kernel's own functions (387 of 1,566) is in no shipped binary. By module, own functions and those not linked: `kernel::applicability` 207 and 197, `kernel::backup` 47 and 27, `kernel::cas` 82 and 18, `kernel::scope` 60 and 21, `kernel::open` 333 and 69, `kernel::envelope` 208 and 19; `kernel::admission` 141 and 0, `kernel::source_descriptor` 27 and 0, `kernel::local_file` 15 and 0. In the daemon: `packing` 83, `vector_generation` 46, `vector_composition` 29, `memory_reviewer` 28, `served_json` 23, `git_reconcile` 11 of its 12.

**Controls.** (1) The same build against itself: a second build of the commit gave the same sha256, and a second run of the script gave the same five lists that I compared (`cmp`, daemon, kernel, memory_store, retrieval, host_runtime). (2) Two functions that the tree itself calls uncalled are absent: `complete_frozen_selection` (`row_ends.rs:172`, `Uncalled`) and `SourcePublisher::publish` (`harness_sources.rs`, module text: "which production does not call"). Functions that the daemon plainly runs are present (`ClaimMaterializer::run_slice`, `publish_screened`). (3) The binary that the tests build, with the feature `test-support` (sha256 `9678a2f0…`), lacks the same 749 and 587 functions and holds 29 more of the four large crates, each a test seam (`inject_fault_for_test`, `kernel::test_clock::offset_ms`).

**Limits.** A symbol that is present can stand behind a branch that no run takes; the census says "cannot be reached" and never "is reached". A wrapper that is absent can have a sibling that is present (`visible_as_of` is absent, `visible_as_of_in_scope_within_budget` is present), so a single absent name proves nothing about a capability; I draw conclusions only from whole modules, from tables with no linked writer, and from operations with one entry. A function that is generic over a closure shows under its instance's name. The release build inlines and was not read. One host, one commit, two builds.

**What it shows for O3.1** stands in three findings of their own: `OUTSIDE-explore-capture-anchor.md` (the anchor that capture writes with every memory, and the engine that would read it), `OUTSIDE-explore-unshipped-ends.md` (deletion with propagation, the sixth source class, the start of a backup and a restore, and eleven Kernel tables that no shipped code can write), and the table `OUTSIDE-explore-table.md`.

**The prototype.** `crates/daemon/tests/shipped_ends.rs` on `eid-outside/eid-1/outside-h380-system` (commit `6388dad678`, 213 lines, no new dependency; `cargo fmt --check`, `clippy --all-features -D warnings` on the target and `scripts/forbid-comment-markers.sh` pass). It reads the symbol table of `env!("CARGO_BIN_EXE_eidnara-host")` and holds two declarations to it:

1. every end of `memory_store::DurableWriteFamily::rows()` that names a function (`Clock`, `Call`, `Delivered`, `Displaced`: 35 function names at this commit) is a function of the Memory Store or the Kernel that the binary holds, and one declared `Uncalled` is not, unless the same name is also declared as called;
2. a table of the six source classes (`OccurrenceClass::ALL`, so a seventh does not compile into the match unnamed) with the function that publishes each and the functions that end it, each marked `Shipped` or `TestsAlone`; it fails a class that is published while nothing linked ends it.

At the tip both pass in 8.65 s (`cargo test --locked -p daemon --test shipped_ends`: "test result: ok. 2 passed"), with `git_commits` declared as published and ended by tests alone. Three planted changes, each run on this host (logs in `~/research/outside/prototype-runs/`, patches beside them):

| Planted change | The tree's own tests | `shipped_ends` |
| --- | --- | --- |
| The sweep `expire_unprepared_captures` renamed in `memory_capture.rs`, the declaration left as it is | `cargo test -p memory-store --lib -- row_ends memory_capture`: "102 passed; 0 failed" | fails: `no function of the binary is named ["expire_unprepared_captures"]` |
| The one product call of `prune_terminal_captures` taken out (`memory_capture.rs:1102`) | `row_ends`: "4 passed"; the capture queue's own tests notice (5 of 98 fail) | fails: `no function of the binary is named ["prune_terminal_captures"]` |
| The call of `retire_unlisted` taken out (`source_capture.rs:1197`) | not run | fails: `RepositoryDocuments: the binary does not hold daemon::source_capture::CaptureJob::retire_unlisted` |

So the first row is the case that only this test catches: a declaration that has gone stale. The second and third are caught by behavior tests as well where those drive the product's road; where the tests call the function themselves, as the twelve tests of the git publisher and reconciler do, behavior tests pass and only the symbol table tells that the product never runs it.

**What I would change.** Take the test, or its first half alone, into the daemon's test lane: it costs one `nm` of a binary that the lane has built and 8.6 s. Its table of source classes is the smallest form of what `row_ends.rs` leaves open for the Kernel ("That another table of `kernel::schema` is absent says nothing of what ends its rows"). What a pass leaves unestablished: that a linked end is called at the right moment, and anything about the plugins' TypeScript.
