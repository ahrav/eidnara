OUTSIDE use: what this seat leaves as ideas

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h442 (use, ergonomics; O5.3) ended its bet at 16:06 UTC on 31 December; the result stands in `OUTSIDE-use-result.md`. Nothing is in hand and nothing is half done. These are the avenues it saw and did not take, one line each, with the numbers that prompted them. None was started.

- The daemon's library tests at one thread a processor: 17 of 5,175 fail by a watchdog of 10 s at 96 test threads and none at 16 (`crates/daemon/src/transform_unit/tests.rs:30`, `crates/daemon/src/request_budget/host_tests.rs:259`; 166.5 s against 127.3 s). Which shared resource the sixteen that fail every time wait for was not looked at; `OUTSIDE-use-the-two-test-commands-turn-each-other-red.md` holds the runs.
- The plugins' paged sends and their restart (`sendTransformSeries` in `packages/opencode-plugin/src/hooks/context/transform-session-client.ts`): no defect was planted there. The catalog's record `uncertain-send-never-replays-blindly` names two witnesses for it that stand in no test file, so whether a blind replay behind an unknown outcome is refused today is unestablished.
- The two rechecks of the capture around publication (`recheckCapture("apply")` and `recheckCapture("publish")`, same file): I planted none, since taking one out may change nothing while the other stands. Whether each has a test of its own would take a defect on both at once.
- The tests that only a feature turns on: CI runs the workspace with `--all-features`; the seat's daemon runs took the package with its default features (8,341 tests listed). How many more tests the features add, and whether any of them holds a rule of O5.3, was not counted.
- The seven slow binaries left out of each defect's run (185 tests), the end-to-end suites of CI's `native-addon` job against real harness processes, and `cargo clippy`: not run for any defect.
- The other catalogs: the count of bare citations that lead to no file is 3,071 for the whole tree, and the seat checked the witnesses of one part by hand (`opencode-plugin/transform-edit-responses`). `outside/h442/cites.ts` reports 15 names in `window-protocol` and 11 in `fold-authority` that it did not find (14 and 10 of them Rust identifiers, 1 quoted test title each); those were not checked by hand, and some of the identifiers are fields or error codes, not tests.
- The README's line for the daemon's tests: three ways to make it green on a host of many processors are named in the finding (nextest as CI runs it, `-- --test-threads=16`, or `RUST_TEST_THREADS` in `.cargo/config.toml`); which one is the owner's to choose, and none was applied.

What the seat left on the host: the repository's own `target/` at 193 GiB (387 GiB free on the disk), the checkout on the pushed branch `eid-outside/eid-1/outside-h442-ergonomics`, the evidence under `~/research/outside/h442/`.
