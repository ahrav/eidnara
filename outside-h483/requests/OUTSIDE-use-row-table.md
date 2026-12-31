OUTSIDE use: the result table of seat h483, the 45 rows of the fault registry each run by its own words and by the seat's prototype

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h483 (use, ergonomics; O6.4). Build: `origin/main` at `ef6c644f22` (31 December, 22:07 to 23:00 UTC), host x86_64 with 96 cores, cargo 1.98.1, Bun 1.3.14, Node 24.24.0 first on PATH, OpenCode 1.19.6. Each row ran once by the command that its words give, unless a line says more; the times are of one run on a host that at times ran a second test beside it, so they order the rows and measure nothing finer. The row numbers count the registry's rows from 1 in file order.

**The commands.** `C target name` stands for `cargo test --locked -p <the directory under crates/> --test <target> <name>` (`C lib name` for `--lib`), run in the checkout's root. `T file` stands for `bun test tests/<file>.test.ts -t "<the row's title>"`, run in `packages/e2e-tests`. "status, tests, s" is the exit status, the tests that the output reports as passed, and the seconds. The last column is the seat's prototype, `bun scripts/fault-case-run.ts <row>`, in one run of all 45 rows (16 minutes, 44 ran, row 45 not run, exit 1).

**Kinds.** R: a Rust test in a file of its own or under `src/` (10 rows). D: a Rust test in a directory of `tests/`, whose target is the directory (8 rows). P: a probe behind such a test (7 rows). B: a budgeted Rust test (2). F: a conformance case file (7). T: a TypeScript test (11).

| row | case | evidence | kind | by the row's words: status, tests, s | what the passing run names | prototype |
|---|---|---|---|---|---|---|
| 1 | crossed-identities | portable_isolation/case1.rs::case1_two_users | D | `C portable_isolation case1_two_users`: 0, 1, 6.6 | the test | ran, 3.6 |
| 2 | crossed-identities | …case1_two_users#1.12 | P | as row 1; the name pasted with `#1.12` runs 0 tests at status 0 | no probe; the record reads `same` (fixture daemon), `same` (a real build's) | ran, `"same"` |
| 3 | crossed-identities | portable_isolation/case6.rs::case6_identical_names | D | `C portable_isolation case6_identical_names`: 0, 1, 6.2 | the test | ran, 6.3 |
| 4 | crossed-identities | …case6_identical_names#6.11 | P | as row 3 | no probe; record `same`, `same` | ran, `"same"` |
| 5 | crossed-identities | fixtures/denied.json | F | no command in the row; the three runners found by search: scripted 0, 1, 0.6; library 0, 1, 14.4; real build 0, 1, 28.5 | no case file; the real build's report file reads `pass` | ran, 0.6+23.6, `"pass"` |
| 6 | crossed-identities | fixtures/rebind-to-another-workspace.json | F | as row 5 | as row 5: `pass` | ran, `"pass"` |
| 7 | crossed-identities | …case6_identical_names (gap, #2150 open) | D | as row 3 | the test | ran, 6.3 |
| 8 | access-revoked-during-retrieval | portable_isolation/case5.rs::case5_a_revoked_membership#5.2 | P | `C portable_isolation case5_a_revoked_membership`: 0, 1, 1.8 | no probe; record `same`, `same`; `-- --show-output` prints the probe's line | ran, `"same"` |
| 9 | access-revoked-during-retrieval | …#5.1 | P | as row 8 | as row 8 | ran, `"same"` |
| 10 | access-revoked-during-retrieval | …#5.13 | P | as row 8; pasted with `#5.13`: `running 0 tests`, status 0 | as row 8 | ran, `"same"` |
| 11 | stale-updates | fixtures/read-changed.json | F | as row 5 | as row 5: `pass` | ran, `"pass"` |
| 12 | stale-updates | fixtures/changed-after-two-corrections.json | F | as row 5 | as row 5: `pass` | ran, `"pass"` |
| 13 | stale-updates | fixtures/find-stale.json (`scripted`) | F | scripted 0, 1, 0.6 | no case file; the real build's report reads `not_served`, as the row's word says | ran, 0.6 |
| 14 | stale-updates | fixtures/find-stale-corrected.json (`scripted`) | F | as row 13 | as row 13 | ran, 0.6 |
| 15 | stale-updates | daemon-restart-pi::gives the next session … ran throughout | T | `T daemon-restart-pi`: 0, 1, 6.1. Without the addon: 0, 0 pass, 5 skip, 0.3 | the title | ran, 6.1 |
| 16 | stale-updates | compare-scripted::answers with the corrected value … | T | `T compare-scripted`: 0, 1, 235.7. Without the addon: 0, 0 pass, 24 skip, 1.3 | the title | ran, 234.0 |
| 17 | crashes | eval_fault.rs::a_test_binary_child_killed_at_a_named_cut_recovers | B | `C eval_fault …`: 0, 0 passed and 1 ignored, 0.3. With the workflow's budget and `--ignored`: 0, 1, 15.8 | the test | ran, 14.6 |
| 18 | crashes | eval_fault.rs::a_lost_reply_stays_unknown_until_readback_at_after_recovery | B | 0, 0 passed and 1 ignored, 0.3. With the budget: 0, 1, 58.3, of which the test took 14.7 | the test | ran, 14.5 |
| 19 | crashes | daemon-restart-pi::queues each typed statement once … | T | 0, 1, 4.0. Without the addon: 0, 0 pass, 5 skip | the title | ran, 4.0 |
| 20 | crashes | daemon-restart-pi::gives the next session … away for the second | T | 0, 1, 11.1. Without the addon: 0, 0 pass, 5 skip | the title | ran, 11.1 |
| 21 | crashes | daemon/src/source_capture_tests.rs::session_delete_retires_… (gap, #2285 closed) | R | `C lib …`: 0, 1, 0.7 | the test | ran, 0.7 |
| 22 | crashes | derived_state_crash_cut.rs::a_process_killed_between_commit_and_promotion_… | R | 0, 1, 60.4 at its first run | the test | ran, 0.9 |
| 23 | cancellation | portable-contract/tests/transport.rs::a_cancel_before_its_request_starts_… | R | 0, 1, 0.1 | the test | ran, 0.1 |
| 24 | cancellation | transport.rs::an_answer_behind_a_cancel_is_dropped | R | 0, 1, 0.1 | the test | ran, 0.1 |
| 25 | cancellation | portable-contract/src/client.rs::a_request_cancelled_before_its_hand_off_… | R | `C lib …`: 0, 1, 0.1 | the test | ran, 0.1 |
| 26 | cancellation | client.rs::an_answer_decoded_behind_a_cancel_is_dropped | R | 0, 1, 0.1 | the test | ran, 0.1 |
| 27 | cancellation | portable_gateway/scripted.rs::a_find_or_read_that_waited_past_its_deadline_… | D | `C portable_gateway …`: 0, 1, 0.3 | the test | ran, 0.3 |
| 28 | cancellation | compare-scripted::stops a turn at its deadline … | T | 0, 1, 234.0. Without the addon: 0, 0 pass, 24 skip | the title | ran, 234.3 |
| 29 | cancellation | kernel_read_lifetime.rs::a_page_read_cancelled_while_it_waits_… | R | 0, 1, 0.8 | the test | ran, 0.8 |
| 30 | replay | cassette-replay::records a tool loop, replays it faithfully, … | T | first run: 1, `this test timed out after 5000ms` while it built the `eval_runner` example; with `--timeout 600000`: 0, 1, 61.7; a later plain run 0, 1, 3.8. Without the addon: 0, 0 pass, 3 skip, also under `EIDNARA_E2E_REQUIRE_PI=1` | the title | ran, 8.2 |
| 31 | replay | …case6_identical_names#6.3 | P | as row 3 | no probe; record `same`, `same` | ran, `"same"` |
| 32 | replay | …case1_two_users#1.7 | P | as row 1 | no probe; record `same`, `same` | ran, `"same"` |
| 33 | replay | portable_gateway/write_effects.rs::a_write_sent_again_answers_as_the_first_did_… | D | 0, 1, 1.0 | the test | ran, 1.0 |
| 34 | replay | write_effects.rs::a_write_whose_answer_was_lost_with_its_gateway_is_written_once | D | 0, 1, 0.8 | the test | ran, 0.8 |
| 35 | replay | fixtures/shared-case-3-replay-and-fresh-work.json | F | as row 5 | as row 5: `pass` | ran, `"pass"` |
| 36 | disabled | portable_gateway/memory_off.rs::a_mapped_bind_serves_nothing_… | D | 0, 1, 0.8 | the test | ran, 0.8 |
| 37 | disabled | memory_off.rs::with_memory_off_a_project_answers_the_bytes_… | D | 0, 1, 1.1 | the test | ran, 1.1 |
| 38 | disabled | opencode-own-compaction::with Eidnara disabled, … | T | 0, 1, 9.4. Without the addon: 0, 0 pass, 13 skip, also under `EIDNARA_E2E_REQUIRE_PI=1` | the title | ran, 9.5 |
| 39 | disabled | compare-scripted::answers and calls the model with memory turned off … | T | 0, 1, 234.8. Without the addon: 0, 0 pass, 24 skip | the title | ran, 234.3 |
| 40 | adapters-and-old-stores | pi-smoke::loads the built extension, … | T | 0, 1, 1.8. Without the addon: 0, 0 pass, 2 skip | the title | ran, 1.9 |
| 41 | adapters-and-old-stores | rust-smoke::boots Rust mode … | T | 0, 1, 7.1; two earlier runs on the busy host: 1, `a beforeEach/afterEach hook timed out` at 5 s; 6 of 6 on the quiet host. Without the addon: 0, 0 pass, 1 skip, also under `EIDNARA_E2E_REQUIRE_PI=1` | the title | ran, 7.3 |
| 42 | adapters-and-old-stores | memory-store/tests/baseline.rs::this_build_opens_the_stores_… (gap, #2381 open) | R | 0, 1, 0.1 | the test | ran, 0.1 |
| 43 | adapters-and-old-stores | lifecycle_cli.rs::status_does_not_answer_healthy_… | R | 0, 1, 0.9 | the test | ran, 0.9 |
| 44 | adapters-and-old-stores | portable_release_root.rs::a_root_of_the_pinned_build_is_served_… | R | 0, 1, 3.7 | the test | ran, 3.7 |
| 45 | adapters-and-old-stores | standing-rules-older-store::stands in the first request … (`none`; gap, #2381 open) | T | 0, 0 pass, 4 skip, 0.7: no earlier release is named on this host | nothing; a whole run prints `NOT READ: …` | not run: `the test was skipped`, 0.8 |

**Read by condition of the statement.** Every row that a run could reach passed: 44 of 45, and row 45 is the registry's own `none`. The seven probes read `same` on the fixture daemon and on a real build's daemon (`PORTABLE_ISOLATION_DAEMON=build`; no job of `.github/workflows/ci.yml` sets that, the comparison's isolation run does). The five `scripted+build` case files read `pass` in the real build's report.

| condition | rows | rows of kind R or D, which a plain `cargo test` of the row's name runs to a line that names the test | what the others need |
|---|---|---|---|
| crossed identities | 7 | 3 (rows 1, 3, 7) | 2 probes: the record or `--show-output`; 2 case files: a search for their runners |
| access revoked during retrieval | 3 | 0: all three are probes of one test, which runs from its words and names none of them | the record or `--show-output`; one `mod` line holds all three (finding `OUTSIDE-use-holder-edits`, E12) |
| stale updates | 6 | 0 | 4 case files: a search; 2 TypeScript rows: the harness prerequisites, else a skip at status 0 |
| crashes | 6 | 2 (rows 21, 22) | 2 budgeted rows: a value from the workflow; 2 TypeScript rows: the prerequisites |
| cancellation | 7 | 6 | 1 TypeScript row: the prerequisites and four minutes |
| replay | 6 | 2 (rows 33, 34) | 2 probes, 1 case file, 1 TypeScript row |
| a disabled Eidnara | 4 | 2 (rows 36, 37) | 2 TypeScript rows |
| (adapters and old stores) | 6 | 3 (rows 42, 43, 44) | 3 TypeScript rows, one of them run by no job |

**The prototype against today, on the same rows.** With the addon moved aside, today's command of each of the 11 TypeScript rows ends at status 0 with 0 passed (`~/research/outside/rows-noprereq/results.tsv`); the prototype's run of the same 11 rows ends at status 1 with `0 of 11 rows ran` and `the test was skipped` at each (`prototype-run-ts-noprereq.txt`). With everything present, today 10 of 45 rows run from their words alone to a line that names the test and 8 more with the rule of the directory; the prototype runs 44 of 45 from the row's number and prints the probe's report or the real build's result where the row has one (`prototype-run-all.txt`).

**Limits.** One host, one run a row (rows 30 and 41 more, as said), 31 December, one commit. A pass says that the named test passed here; it does not say that the test would fail without its fault, which the seat h433 took up. The Rust rows ran under `-p <package>` with default features, not under the jobs' `--workspace --all-features` with nextest; a build of that kind stood beside (`cargo test --workspace --all-features --locked --no-run` of the same targets ended at 0). I did not run `eval:compare`, so the copy of the registry in a run's directory and the report over it are read from the code and from the page that the tree keeps as the step's expected output. The first runs of rows 22 and 18 hold one-time work (row 22's test took 60.2 s once and 0.9 s later; row 18's 58.3 s hold 43.6 s of cargo's own build step). The records: `~/research/outside/` on the seat's host, and `outside-h483/` on the branch `eid-outside/eid-1/outside-h483-ergonomics`.

**Added at 00:00 UTC on 1 January: each row's job.** `outside-h483/records/runs-by-job.tsv` on the branch gives for each of the 45 rows the job and the step of `.github/workflows/ci.yml` whose command starts its evidence, by the three patterns of the Rust test shares and by the parts of the retained end-to-end suite (the script: `outside-h483/scripts/runs-by-job.ts`). In counts: 17 rows in the step "Tests" of the job `eval campaign (S0, budgeted)` (`--test '[l-r]*'`: the ten rows of `portable_isolation`, the five of `portable_gateway`, `lifecycle_cli`, `portable_release_root`), 2 in its step "S0 campaigns", 5 in shard 1 of `test (1.98)`, 3 in shard 2, the 7 case files in shard 2 for the scripted provider and the five `scripted+build` ones in that same step "Tests" for the real build, 1 TypeScript row in the part `fixture-1` and 9 in `fixture-2` of `native addon package`, and row 45 in no job. No `runs` word is without its step. One thing a reader of the head can trip on: 17 `gates` rows run in the job whose name the head gives to `budget`.
