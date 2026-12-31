OUTSIDE explore: prototype, a run asks the build which versions it serves, and a case file keeps one verdict whatever ran beside it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h427 (explore, fields), for the source's statement O4.4; the prototype that the finding `OUTSIDE-explore-verdict-by-company` names. Host x86_64, default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, the prototype on `eid-outside/eid-1/outside-h427-fields` at `d134a8e6ec` (`crates/portable-conformance/src/suite.rs` +88 -1, `src/lib.rs` +1 -1, and the measurement's files).

**The idea, from build systems.** A build system may shard a test, run it in any order and keep its result only where the result is a function of declared inputs. The suite's verdict for a case has one input that no case file declares: which versions of the contract the build serves. The run learns it from whatever Bind answers its cases happen to draw (`Run::hear`), and `report` rewrites a failed case as `not_served` from that. The prototype makes the input one that the run can always get: where a case failed at a step, needs a version, and no answer of the run has told whether the build serves it, the run asks.

**What it does.** `run_asking(provider, cases, host_revision)` stands beside `run`, which is unchanged. Behind the last case, `Run::is_untold` asks of each failed case whether some set of its `needed_versions` holds no version that was shown served while `unserved_version` decides nothing. If one is so, `Run::ask_versions` opens a store of its own, states a workspace `case-<count>-versions` and sends one Bind on a gateway `versions` that offers the one version 4294967295, which no build serves. A refusal that passes the checks of an `unsupported_version` (its id echoed, its list 1 to 16 positive versions disjoint from the offer) is heard as any Bind answer is; any other answer, or a provider that fails, tells nothing and the cases stay failed. A run in which no failed case needs to know sends no call more than `run`.

**The comparison** (verdicts that differ from the whole directory's run; every run on a fresh provider; same arrangements, seeds and host for both columns):

| provider, directory, arrangement | `run` (the default branch) | `run_asking` (prototype) |
|---|---|---|
| pinned build of release 1, `fixtures-version-2`, each of 83 files alone | 15 of 83 | 0 of 83 |
| pinned build, `fixtures`, each of 51 alone | 0 of 51 | 0 of 51 |
| pinned build, both directories: again, reverse, 5 orders, 5 halves, the shared files | 0 of 1,279 | 0 of 1,279 |
| scripted `new`, `fixtures-version-2`, alone / every ordered pair | 6 of 83 / 96 of 13,612 | 0 / 0 |
| scripted `memory_only`, `fixtures-version-2`, alone / every ordered pair | 6 of 83 / 108 of 13,612 | 0 / 0 |
| scripted, all seven modes by three sets, alone and pairs together (67,368 runs, 132,860 verdicts) | 228 | 0 |
| scripted, the same with again, reverse, 20 orders, 20 halves, the shared files | 0 | 0 |
| real build of the tip, both directories, every arrangement (1,413 verdicts) | 0 | 0 |
| whole directory's report, `run` against `run_asking`, byte for byte | | the same bytes in 21 of 21 (scripted), 2 of 2 (pinned) and 2 of 2 (tip) |
| time of the fifteen files alone on the pinned build, summed (12 runs at a time) | 25.65 s | 25.85 s |
| `cargo test --locked -p portable-conformance --no-fail-fast` | passes | passes (the suite's tests call `run`) |

The same build against itself: the control arrangement `again` gave 0 of 134 on each build and 0 on every scripted mode, and three runs of `fixtures` in one piece on the tip's build took 14.29, 14.38 and 14.33 s, so the 0.2 s of the last time row is inside the spread of runs that share the host with eleven others.

**What it changes on purpose** (corrected at 11:25 UTC: I first wrote four tests, from a run that stopped at the first test program that failed; the run with `--no-fail-fast` gives eight). Where `run` itself asks (the prototype's first form, before I put it beside `run`), eight tests of the crate fail, each of which states today's rule "a failed case whose versions no answer told of stays failed" (`src/lib.rs`) or counts a client's lines. Four of `tests/suite.rs`: `a_failed_case_stays_failed_where_the_build_serves_its_version_or_no_answer_told_of_it`, `a_case_stopped_ahead_of_its_first_step_stays_failed_and_one_stopped_at_a_statement_does_not`, `an_answer_to_a_bind_that_never_came_to_the_choice_of_the_version_tells_of_none` and `a_bind_answer_that_breaks_the_contract_tells_of_no_version_it_passed_by`. Two of `tests/version_2.rs`, `a_wrong_answer_to_a_write_fails_its_case_at_that_step` and `a_wrong_answer_to_a_capture_fails_its_case_at_that_step`, whose last lines hold `write-on-version-1.json` and `capture-on-version-1.json` alone on `ScriptedProvider::new()` to `fail` with `MalformedRequest`, the very verdict that the directory's run does not give them. One of `tests/version_2_checks.rs`, `each_request_of_version_2_fails_its_case_on_a_provider_that_carries_none` (a provider of version 1 alone behind `ThroughClient`; the case now reads `not_served`, version 2). One of `tests/through_client.rs`, `a_line_written_outside_any_step_is_listed`: the question is one more Bind through the client, which the client's listing names "step 2 of the run, a bind of case 2". The other 342 of the crate's 350 tests pass (`~/research/outside/conf-tests-run-asks-versions.log`). A ticket that takes the idea rewrites those eight to the new rule: a failed case whose versions no answer told of is asked about once. With both prototypes inside `run`, twelve fail (`conf-tests-run-asks-both.log`): the eight, and four that hold a rule between two cases to the later case (`a_failed_case_names_the_rule_or_the_bound_its_provider_broke`, `a_class_that_changes_between_two_cases_fails_the_second`, `a_build_that_lists_a_word_under_one_version_alone_fails_a_run_that_binds_both`, `leased_work_is_held_to_its_own_name_its_bounds_and_its_own_parts`).

**What it must not do, and what I checked.**
- It must not excuse a case on a build that serves the version: a version that any answer showed served is never asked about and never told unserved (`is_untold` reads `shown`); on the tip's build no verdict and no byte of a report moved.
- It must not learn from a faulty answer: only a refusal that passes the checks the suite already makes of a refusal is heard, and under the request id the suite sent.
- It must not change a run that needs no answer: the 25 whole-directory reports above are the same bytes.
- One reading it widens, read from the code and not run: a build that lists its versions rightly to the question and answers a case's own Bind with a version it was not offered is then read as not serving that version, where `run` alone leaves the case failed. The directory's run reads it so today wherever another case drew the list (`versions_listed` holds for the whole run), so the prototype makes the single file agree with the directory and does not add a reading.
- Not measured: `ThroughClient` and `ThroughProgram` in front of the provider (the question is one more Bind through them), a provider that fails its `open` behind the last case, and a run on a loaded host.

**What I would hand a ticket.** Either this (`suite.rs` +88 -1 with its comments, eight tests rewritten, one sentence of `src/lib.rs` and of the README's paragraph on the report), or the change of the fixtures that the first finding names as its second way. The first keeps every case file as it is and holds for files not yet written; the second needs no change of the suite.

**The commands**, the arrangements of the first finding with `H427_RUN=asking` in front:

    H427_RUN=asking H427_OUT=<dir> cargo test --locked --release -p portable-conformance --test outside_h427 -- --exact a_case_keeps_its_verdict_in_every_arrangement_on_the_scripted_provider      # 96 s
    H427_RUN=asking H427_OUT=<dir> H427_PHASE=pinned H427_WORKERS=12 H427_SEEDS=5 cargo test --locked -p portable-conformance --test outside_h427 -- --exact a_case_keeps_its_verdict_in_every_arrangement_on_the_pinned_build      # 36 s
    H427_RUN=asking H427_OUT=<dir> H427_PHASE=arrange H427_WORKERS=12 H427_SEEDS=5 EIDNARA_TEST_SEEDER_BIN=$PWD/target/debug/examples/test_seeder cargo test --locked -p daemon --test outside_h427_real -- --exact a_case_keeps_its_verdict_in_every_arrangement_on_a_real_build      # 58 s

The records: `~/research/outside/pinned-asking/`, `scripted-asking/`, `real-asking/` beside `pinned/`, `scripted/`, `real/` of the first finding.

**Added at 11:01 UTC, two things measured since.** (1) A program between the suite and the build: the pinned build's arrangements with `env` in a client's place (`ThroughProgram`, `H427_THROUGH=program`, 2 random orders and 2 halves, 148 runs, 813 verdicts a column): 15 of 83 files alone differ under `run`, 0 under `run_asking`, and the whole directory's report is the bytes of the run with no program, under both. So the line "Not measured: `ThroughProgram`" above no longer holds; `ThroughClient` stays unmeasured. (2) At `8ad5c20312`, which also holds the second prototype (`OUTSIDE-explore-rule-between-two-cases`), the three studies under `run_asking` once more: 0 verdicts differ on the scripted provider's seven modes, on the pinned build (1,413 verdicts) and on the tip's build (1,413), and the 25 whole-directory reports are the bytes of `run` at the default branch. Records: `~/research/outside/pinned-through/`, `pinned-through-asking/`, `at-8ad5c20312/`.
