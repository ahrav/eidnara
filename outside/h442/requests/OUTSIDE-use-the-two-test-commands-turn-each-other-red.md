OUTSIDE use: the README's command for the daemon's tests is red on an unchanged tree, and its command for the packages is red beside the daemon's

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h442 (use, ergonomics; O5.3), the contributor's seat. Build: `origin/main` at `a90cd67be2d2ec8029f524eb1fc65c46e6cacf3f`, unchanged for every run below. Host: x86_64 Linux, 96 processors, 369 GiB of memory, the checkout on an NVMe disk (600 GiB, 387 GiB free at 15:07 UTC); Bun 1.3.14, Node.js 24.24.0, cargo 1.98.1; 31 December 2026.

The README's "Development" gives an engineer three commands, of which two run tests:

```
bun run check:repo                                   # typecheck, lint, tests, and build of every package
cargo test --locked -p daemon                        # the daemon's suite
```

An engineer who changes the code behind O5.3 changes both sides (the plugins' client and the daemon), so both commands are theirs to run, and the natural way is side by side in two terminals: one takes four to six minutes, the other builds for minutes first. On this host the plugins' tests are green alone and red beside a build or a run of the daemon's tests (5 of 13 runs), and the README's command for the daemon is red by itself: 2 runs of 2, with the plugins' tests beside it and with nothing beside it (the second run is added at the end; the file's name is from before it).

### The runs (all on the unchanged tree)

| what ran | what ran beside it | result |
|---|---|---|
| `bun run test` in `packages/opencode-plugin` | nothing of the daemon's (Pi's suite alone) | 0 failed of 7,808, 219.6 s |
| `bun run test` in `packages/pi-plugin` | nothing of the daemon's | 0 failed of 1,830, 93.9 s |
| the same two | the first build of the daemon's tests (`cargo test --locked -p daemon --no-run`, cargo's default jobs, 400 s) | OpenCode: 3 failed, 365.8 s: "TUI entry's repair of a conflict > nothing but a typed yes edits a file, and another plugin's least of all [17487.83ms]", "findBoundaryUserMessage > finds a prior user across a long assistant/tool span [7899.96ms]", "reuses and invalidates session DB statements on Bun and node:sqlite [30002.79ms]". Pi: 2 failed, 162.4 s: "error: did not hold within 3 s: () => checkpoints.length === 1" and "() => pi.demandStart.mock.calls.length > 0" |
| the same two | `cargo test --locked -p daemon` running its tests (niced 10) | 0 failed, 222.2 s and 95.4 s |
| `cargo test --locked -p daemon` (niced 10, 64 build jobs) | the two plugin suites | exit 101 after 138.4 s: "test result: FAILED. 5140 passed; 17 failed; 18 ignored; 0 measured; 0 filtered out; finished in 137.69s". 13 of the 17 say "test operation must finish before the watchdog: Elapsed(())" (`crates/daemon/src/transform_unit/tests.rs:30`, `request_budget/host_tests.rs:259`), two "shutdown must join blocked history_summarizer call site: Elapsed(())", one "the shutdown returns once the job has ended: Elapsed(())", one "kernel operation exceeded its deadline". cargo stops there: the other 155 test binaries of the package were not run |
| `bun run check:repo` (whole) | one build and one run of the daemon's tests by nextest (niced 10) | exit 1 after 358 s, in the tests of OpenCode's plugin: 4 failed of 7,808 ("models-dev-cache (SDK-only) > ... a saved file that is a link or too large counts as none ... [5959.80ms]", "... a directory with windows under the floor alone ... [9371.61ms]", "readSessionChunk > bounds the block-token memo by retained characters as well as entries [6469.20ms]", "reuses and invalidates session DB statements on Bun and node:sqlite [30000.71ms]"), each with "this test timed out after 5000ms" or "after 30000ms". The script ends there: Pi's tests, the CLI's, the end-to-end package's, the scripts' and the build were not run |
| the daemon's tests as CI runs them, `cargo nextest run --profile ci --locked -p daemon` without seven slow binaries (niced 10) | two plugin suites | 8,156 passed, 0 failed, 378.4 s |
| `bun run test` in `packages/opencode-plugin`, ten more runs (each with one of the seat's planted defects) | builds and nextest runs of the daemon (niced 10) | in 3 of the 10 one more test failed for the load alone, the same test each time: "conflict-warning senders route through sendIgnoredMessage > finds a warning buried under more than the SDK window through OpenCode's database [6428.03ms]" and "[6967.35ms]" and, in a third run, "[6342.72ms]", each with "this test timed out after 5000ms"; it takes 640 ms alone (six runs: 639 to 645 ms) |

So of 13 runs of the plugin suites with a build or a run of the daemon's tests beside them, 5 had tests fail that pass alone (3+2, 4, 1, 1 and 1 tests), each by a time limit: Bun's 5 s for a test, a helper's 3 s (`did not hold within 3 s`), and 30 s. And the one run of the README's own command for the daemon failed 17 tests by a 10 s watchdog.

### What the documents say about it, and what they do not

- `.github/workflows/ci.yml` runs the daemon's tests with `cargo +1.98 nextest run --profile ci --workspace --all-features --locked`, and says why in a comment of the job `stable`: "tests that disturb each other in one process: nextest gives each test a process of its own". `.config/nextest.toml` says three times that a test's bound is "measured on an unloaded runner" or "an unloaded host" and gives ten groups of tests the whole machine (`threads-required = 'num-test-threads'`).
- The README gives `cargo test --locked -p daemon`, the form in which the tests share one process, and says nothing of nextest, of load, or of running one command at a time. `AGENTS.md` says "Use `.github/workflows/ci.yml` as the source of truth for required checks", which an engineer reads as "CI decides", not as "run nextest here".
- The first red line that the engineer sees is then a test of another file than the one they changed, with words about a time limit. In the seat's runs that cost a look at each such failure to rule it out (the test alone, with and without the change).

### What I would change

- In the README's "Development": give the daemon's command as CI runs it (`cargo nextest run --profile ci --locked -p daemon`, with the install line for cargo-nextest that CI uses), and say in one sentence that the test commands are run one at a time, since their time limits are measured on an unloaded machine.
- Where a test holds a limit of 3 s, 5 s or 10 s on work that takes 0.6 s alone, the limit is the cheap part to change; the three that failed more than once here are named above (`reuses and invalidates session DB statements on Bun and node:sqlite`, twice at 30 s; `finds a warning buried under more than the SDK window through OpenCode's database`, twice at 5 s).

### Limits

One host with 96 processors and an NVMe disk; a smaller machine may behave otherwise in either direction. The load beside each run was this seat's own other runs, not a controlled one, and the runs beside the daemon's tests were niced in the daemon's disfavour. The README's `cargo test --locked -p daemon` was run twice, once with the plugin suites beside it and once alone (added below). `cargo clippy` was not run.

### Added 15:31 UTC: the README's command for the daemon with nothing beside it

`cargo test --locked -p daemon` as the README gives it: not niced, cargo's default jobs, no other run of the seat's on the host (load average 1.6 at its start), on the unchanged tree.

```
exit=101 seconds=365
running 5175 tests
test result: FAILED. 5140 passed; 17 failed; 18 ignored; 0 measured; 0 filtered out; finished in 166.50s
     13 test operation must finish before the watchdog: Elapsed(())
      2 shutdown must join blocked history_summarizer call site: Elapsed(())
      1 the shutdown returns once the job has ended: Elapsed(())
      1 The search service number 37 listens on its own port.: <project-memory> ...
```

Sixteen of the seventeen are the tests that failed in the first run (10 of `tests::blocking_unit_tests::host_tests`, 3 of `tests::request_budget_host_tests`, `tests::shutdown_returns_only_once_a_blocking_store_job_has_ended`, and the two `tests::shutdown_cancels_actual_spawned_history_summarizer_*_call_site`). The seventeenth differs: `kernel_routes::chain::tests::under_the_row_total_alone_a_ring_of_links_written_by_hand_ends_the_walk` in the first run, `tests::memory_auto_delivery_tests::work_in_progress_fills_a_quarter_of_the_budget_beside_the_lasting_statements` in this one. As in the first run, cargo stops behind the library's tests, so the other 155 test binaries of the package are not run.

The sixteen pass where they run without the other tests of the binary, in the same single process:

```
$ cargo test --locked -p daemon --lib -- blocking_unit_tests::host_tests request_budget_host_tests \
    shutdown_returns_only_once_a_blocking_store_job_has_ended shutdown_cancels_actual_spawned_history_summarizer
running 18 tests
test result: ok. 17 passed; 0 failed; 1 ignored; 0 measured; 5157 filtered out; finished in 2.45s
```

and every test of the library passes under nextest, which gives each a process of its own (8,156 tests of the package passed, 378.4 s). So on this host the README's command for "the daemon's suite" is red on an unchanged tree by itself, in 2 runs of 2, and the plugins' tests beside the first run were not the cause: the tests disturb each other in one process, as the comment in `ci.yml` says. An engineer who runs the README's command after a change of the daemon gets 16 or 17 failures that are not theirs, each a time limit, and gets no run of the 155 binaries behind them, among them `harness_sources`, which holds the test that refuses a tool's output admitted as the user's words (`OUTSIDE-use-table-2.md`, d09).

What stands of the title's first form: the packages' command is red beside a build or a run of the daemon's tests (5 of 13 runs). What does not: the daemon's command needs nothing beside it to be red here.

Left open here and tried in the next addition: whether the README's command passes where the test harness starts fewer threads.

### Added 15:35 UTC: the same command with sixteen test threads passes, and is faster

The paragraph above left open whether fewer threads pass. Run alone on the unchanged tree:

```
$ cargo test --locked -p daemon --lib -- --test-threads=16
running 5175 tests
test result: ok. 5157 passed; 0 failed; 18 ignored; 0 measured; 0 filtered out; finished in 127.30s
exit=0 seconds=128
```

against "5140 passed; 17 failed; ... finished in 166.50s" with the harness's own choice, which is one thread a processor, 96 here. So the README's command is red on this host for the count of its processors alone, and a host of 16 would not show it. One run each; the library's tests alone, not the other 155 binaries.

That gives a third way beside the two under "What I would change": name the bound in the README's line (`cargo test --locked -p daemon -- --test-threads=16`), or set it once for every caller in `.cargo/config.toml`, which holds an `[env]` table already (`RUST_TEST_THREADS`; nextest starts each test alone and is not touched by it). Which of the three is the owner's to choose; the measurement is the same for each.

### Sentences of the documents that these runs contradict

- `README.md`, "Development": "`cargo test --locked -p daemon                        # the daemon's suite`". On this host the command runs the first of the package's 156 test binaries, fails 17 of its 5,175 tests by time limits on an unchanged tree (2 runs of 2), and ends there.
- `README.md`, "Development": "`bun run check:repo                                   # typecheck, lint, tests, and build of every package`". Beside a build and a run of the daemon's tests it ended in the tests of the third of seven test steps (OpenCode's plugin) with 4 time limits passed, so the tests of four packages and of the scripts, and the build, did not run (1 run).

### Added 16:02 UTC: the whole of the README's command with sixteen test threads

```
$ cargo test --locked -p daemon -- --test-threads=16        (alone, unchanged tree)
exit=0 seconds=1470
164 lines "test result: ok."; together 8356 passed; 0 failed; 111 ignored
```

So with the bound the README's command runs every test binary of the package and its doc tests and is green here, in 24.5 minutes; without it, it is red after the first binary (166.5 s of tests behind the build). The library's tests passed in both runs with the bound (127.30 s and 127.14 s). One run of the whole.
