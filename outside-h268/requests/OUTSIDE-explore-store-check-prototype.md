OUTSIDE explore: a prototype for the Memory Store's open: SQLite's own check finds 4 of 4 damaged stores at the start at no measurable cost, and shows what stands in the way: a refused Memory Store takes down the block, the list, Find and Read, which are served from the Kernel

## What I need

Nothing. This is an outside seat's finding for the lead: a prototype with its measured comparison, for the idea in `OUTSIDE-explore-memory-store-is-not-looked-at.md`.

## What I have

Seat h268 (explore, system), host x86_64, 29 December 2026, 17:17 to 17:21 UTC. The prototype is the fourth commit on `eid-outside/eid-1/outside-h268-system` ("Prototype: the Memory Store is checked at its open"), `crates/memory-store/src/lib.rs`, +16. Not for landing as it stands.

**The change.** `MemoryStore::open` runs `PRAGMA quick_check(1)` behind `open_sqlite_by_header`, as the Kernel's open does (`classify_open_kernel`, `crates/kernel/src/open.rs:1637`), and answers a finding, or the engine's error, as `StoreError::Damaged` with the store's path. The daemon already has the words for that variant (`store_open_failure`, `crates/daemon/src/lib.rs:822`).

**The comparison.** The labs of row B11 again on the fixture host built with the change (`zc1` the control, `zm12`, `zm13`, `zm14`, `zm06` a damaged page of `tags`, of `history_segments`, of `cache_state`, of an empty table; `zm05` the store removed), each one run, against the tip's labs of the same names without the `z`. `evidence/store-check-prototype/`, `surfaces/z*.json`.

| | tip | prototype |
|---|---|---|
| the daemon's start, control | 0.76 s (`c1`; 0.73 to 0.82 s in 113 starts) | 0.77 s (`zc1`) |
| the start on a damaged store | 0.76 s, no line (`m12`, `m13`, `m14`, `m06`) | 0.75 to 0.76 s, and one line (below), 4 of 4 |
| what is found | nothing at the start; the session that reads the page fails pass by pass | the tree and the page: `Tree 37 page 285` (`tags`), `Tree 16 page 321` (`history_segments`), `Tree 4 page 332` (`cache_state`), `Tree 101 page 101` (the empty table, which no reader met at the tip) |
| new sessions' block | as before | none, in every session |
| the list | as before | "Memory is unavailable because the store failed or lost its lease. (unavailable:store_unavailable)" |
| Find and Read through the gateway | as before | `{"source":"memory","outcome":"unavailable"}`, 34 of 34 |
| the agent's search | answered | "Error: Memory is unavailable because the store failed or lost its lease." |
| what Pi shows unasked | behind the third bare request of the one session: "Eidnara could not prepare the last three requests of this session ..." | nothing: 0 warnings in the new session's 21 requests; `/eidnara-status` says "Session status is unavailable: store not opened (no HELLO_ACK storage seam yet)" |
| typed messages | read for memory | wait: `memory capture checkpoint pending: store not opened` |
| the store removed (`m05` / `zm05`) | a new store, no line | the same: a new store, no line (the check has nothing to find) |

The daemon's line at the start of `zm12`, whole:

```
daemon: store open failed: store: storage backend: *** in database main ***?Tree 37 page 285: btreeInitPage() returns error code 11; SQLite reads the memory store "/data/tsw/tmp/h268.CwYOBU/zm12/d/eidnara/context/store.db" as damaged, and it is not served. A copy taken while a daemon ran is a likely cause; a failed read of the disk can look the same, so check the disk first. Close every harness, stop the daemon, move that file, any `-wal`, `-shm` and `-journal` file beside it and the `kernel` directory away, and put a whole copy of them in their place (docs/memory-reviewer-operations.md, section 5).
```

**What it shows.** The check costs nothing that a start can measure here (stores of 3 to 4 MB; `PRAGMA quick_check` alone took 5 ms in `evidence/quick-check.txt`) and finds all four, with the line the tree already wrote for this case. And it shows why the check alone is not the change: once the Memory Store is refused, the daemon serves no memory at all, although on the tip, with the same damaged file, the block of a new session, every list page, and all 34 Finds and 46 Reads read as before, because they are served from the Kernel store. So today's silence keeps most of memory working, and the honest refusal takes all of it. The shape that the two together suggest is the one the search projection already has: the Memory Store's loss should cost what the Memory Store alone gives (a session's fold and stored history, the notes, the capture queue), said once at the start and on `status`, while the Kernel's surfaces go on.

**Limits.** One run a cell. With the change `cargo clippy -p memory-store --all-targets --all-features --locked -- -D warnings` is clean and the crate's 378 unit tests pass; of its test binary `baseline` 15 pass and 1 fails, `a_store_whose_capture_queue_is_damaged_is_refused_by_name`: it damages the root page of `memory_capture_jobs`, the table whose queue the open resumes today, and fixes the cause's words to "database disk image is malformed", where the check now answers `Tree 11 page 11: btreeInitPage() returns error code 11` one statement earlier, still as `Damaged` with the store's path. The crate's other eight test binaries pass with it (`cargo test --locked -p memory-store --no-fail-fast`: 571 passed, 1 failed, 1 ignored in all; `evidence/tests/memory-store-all-tests-with-the-store-check.log`). The whole workspace's tests were not run with the change, so a test of the daemon that opens a damaged Memory Store may fail beside it. The check treats every error of the pragma as damage, also a busy database; a store of gigabytes was not timed (the Kernel's open reads its file through first for that reason, `read_through`).
