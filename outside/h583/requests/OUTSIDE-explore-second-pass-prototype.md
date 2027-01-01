OUTSIDE explore: a prototype gives the live memories back behind any count of expired approaches: a second pass of the lanes, with its measured cost

## What I need

Nothing. This is an outside seat's finding for the lead. It is the measured comparison for the finding OUTSIDE-explore-expired-rows-take-lane-places.

## What I have

(Changed at 21:07 UTC, behind the lead's receipt of 21:01: the first text of this request gave a rule of widening that could ask up to 32 times, and called it doubling. The prototype now doubles, and the table below is measured again on it. Its figures differ from the first text's by about 1 percent.)

Seat h583 (explore, fields), for the source's statement O3.1. Base: the default branch at `4660e6fa98794ec18b45ca6887db35b3507e9959`, host x86_64. Branch `eid-outside/eid-1/outside-h583-fields`; the prototype is its third commit, the logs stand under `outside/h583/`.

**The prototype.** `execute` in `crates/daemon/src/query_route.rs`, the one path of the handler and the evaluator: claim validation counts the ranked rows of rejected approaches that it found expired (`QueryOutcome::expired`), and where a pass dropped some, the lexical lane stopped at its accepted bound and the answer has room, the lanes are asked again with `lexical_accepted` twice as wide and `fused_union` wider by as many rows, until a pass drops none, the lane is no longer cut, or the lane reaches `lexical_scan_rows`: at most six passes at the production limits (128 doubled five times is 4,096). About 60 lines; no schema, no wire name and no limit of the manifest changes. This is what a database calls an iterative scan: read on in the index until enough rows pass the filter.

**The run.** The same test as in the finding, `h583_expired_sweep_prints_what_a_search_answers`: two live memories and E rejected approaches that expire at the instant of the search, which the lexical lane ranks ahead of them; search `zeta` at the production limits; release build, 31 runs each, two invocations. Command: `H583_RUNS=31 cargo test --release --locked -p daemon --test query_route h583_expired_sweep -- --nocapture --test-threads=1`.

What the search answers at the instant of expiry, and the median microseconds of run 1 / run 2. The tip's columns are from the build without the prototype, the other two from the build with it:

| E expired | tip: entries, live memories | tip: µs | prototype: entries, live memories | prototype: µs | one pass at a lane wider by E (`wider`): µs |
| --- | --- | --- | --- | --- | --- |
| 0 | 4, both | 626 / 649 | 4, both | 651 / 641 | 651 / 637 |
| 40 | 4, both | 3,892 / 3,899 | 4, both | 3,893 / 3,906 | 3,896 / 3,908 |
| 96 | 4, both | 8,196 / 8,216 | 4, both | 8,125 / 8,246 | 8,122 / 8,248 |
| 124 | 4, both | 10,273 / 10,296 | 4, both | 10,367 / 10,382 | 10,367 / 10,395 |
| 125 | 3, both | 10,217 / 10,292 | 4, both | 20,715 / 20,816 | 10,451 / 10,485 |
| 126 | 2, live-2 alone | 10,170 / 10,338 | 4, both | 20,871 / 20,979 | 10,615 / 10,648 |
| 127 | 1, live-2 alone | 10,294 / 10,355 | 4, both | 20,870 / 20,991 | 10,650 / 10,697 |
| 128 | 0, none | 10,166 / 10,201 | 4, both | 20,924 / 20,863 | 10,747 / 10,700 |
| 129 | 0, none | 10,057 / 10,164 | 4, both | 21,152 / 21,274 | 11,046 / 11,102 |
| 160 | 0, none | 10,331 / 10,424 | 4, both | 24,197 / 24,082 | 13,739 / 13,650 |
| 250 | 0, none | 10,858 / 11,024 | 4, both | 31,931 / 32,277 | 20,971 / 21,213 |

With the prototype every answer from E = 125 on is `Complete` and not `degraded`, where the tip says `Incomplete accepted_bound` and `degraded`. Below the cut (E of 124 and less) the prototype asks once, and its times are the tip's within the spread: the two runs of one build differ by at most 3.5 percent at E = 0 and by less than 2 percent from E = 40 on, and the two builds by at most 4 percent at E = 0 and by about 1 percent from E = 40 on. Every search of this sweep that needed a second pass was served by it: the lane at 256 holds up to 250 expired rows and the live ones. No run of mine took a third pass; the fixture commits at most 256 operations at once and its source hold takes 1,024 rows.

**What it costs, and the three prices side by side.** The second pass doubles the time of a search that needs it: 20.9 ms against 10.2 ms at E = 128, to answer two memories in place of none. A lane that left the expired rows out while it accepts would pay one pass, the `wider` column: 10.7 ms at E = 128. A lane that never meets them, because the expiry stands as a number beside the row and a rebuild leaves the expired ones out, would pay the E = 0 line: 0.63 ms. So the prototype mends the answer and leaves the cost; the typed field of the first finding's second proposal is what takes the cost away.

**Checks on the branch with the prototype in.** `cargo test --locked -p daemon --test query_route --test query_route_compressed --test query_route_dense --test query_route_exact --test query_route_handler --test eval_ledger --test eval_seam_probe --test eval_ingestion --test claim_sources`: 28, 19, 7, 9, 17, 20, 1, 8 and 49 passed, 0 failed, 1 ignored (in `claim_sources`); among the 28 the test that fails at the tip, `h583_as_many_expired_records_as_the_lexical_lane_accepts_hide_no_live_one`, and the ticket's own tests of the expiry. `cargo test --locked -p daemon --lib query_route`: 6 passed. `cargo clippy --locked -p daemon --lib --tests -- -D warnings`: exit 0. `cargo fmt --all -- --check`: clean.

**What the prototype leaves.** (1) The dense lane: its k of 64 is cut ahead of claim validation in the same way, and the prototype widens the lexical lane alone; the fixture declares no dense lane, so no run of mine shows it. (2) Rows that validation drops for another cause than expiry (a record marked stale, a hidden one) take lane places in the same way and are not counted here; counting every dropped row in place of the expired ones would be the same loop. (3) A further pass calls the phase hook again, so a caller that counts phases sees each lane phase twice in such a search; the tests that hold the phase list run no such search. (4) A store with thousands of expired approaches ahead of a live memory pays up to six passes of growing width, the last over 4,096 rows. (5) I ran the daemon crate's route, evaluator and claim targets named above and not its whole suite.

**Added at 22:06 UTC: the whole suites with both prototypes in, on this host.** `cargo test --locked -p daemon --no-fail-fast`, alone on the host: 157 test binaries, 8,795 passed, 10 failed, 111 ignored. The 10 are unit tests of the daemon's lib, none of the route: `kernel_routes::chain::tests::under_the_row_total_alone_a_ring_of_links_written_by_hand_ends_the_walk`, three of `write_cancel_tests`, three of `request_budget_host_tests`, and `shutdown_cancels_actual_spawned_history_summarizer_reattach_call_site`, `..._start_call_site` and `shutdown_returns_only_once_a_blocking_store_job_has_ended` (one of them word for word: "shutdown must join blocked history_summarizer call site: Elapsed(())"). Run alone, the ten pass: `test result: ok. 10 passed; 0 failed`. I did not run the suite at the tip, so whether its full run of 5,380 unit tests on 96 threads fails the same ten on this host is not established. `bun test` in `packages/opencode-plugin`: 8,253 pass, 3 fail, all three by their time limit while the daemon's suite ran beside them (`conflict-warning-hook.test.ts`, `read-session-chunk.test.ts`, `read-session-db-cache.test.ts`); the three files alone: 53 pass, 0 fail. `bun test` in `packages/pi-plugin`: 1,888 pass, 0 fail. The extracts stand in `outside/h583/proto-*-whole-suite.extract.log`, the whole logs on this host under `~/research/outside/h583-large/`.

**Added at 22:09 UTC: the lib's unit tests on 24 threads.** `cargo test --locked -p daemon --lib -- --test-threads=24`: `test result: ok. 5362 passed; 0 failed; 18 ignored`. So the ten failures above are of the run on 96 threads on this host and not of the tests with the prototype in: with the other 156 binaries of the whole run (3,443 passed, 0 failed), every test of the daemon crate has passed on the branch, 8,805 in all, the lib's part in this second run.
