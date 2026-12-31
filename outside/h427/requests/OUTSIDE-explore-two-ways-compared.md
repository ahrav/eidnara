OUTSIDE explore: the two ways to give a case file one verdict, measured against each other

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h427 (explore, fields), for the source's statement O4.4; the comparison that the requests `OUTSIDE-explore-verdict-by-company` and `OUTSIDE-explore-prototype-run-asks-versions` leave open: fifteen of version 2's 83 case files read `not_served` in the directory's run on the pinned build and `fail` alone, and I named two ways to end that. Both now ran. Host x86_64, default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, branch `eid-outside/eid-1/outside-h427-fields` at `53ccb6f708` and the commit behind it that lets the measurement take a changed directory (`H427_V2_DIR`).

**Way 1, the suite:** `run_asking` asks the build which versions it serves where a failed case needs to know (on the branch). **Way 2, the files:** each of the fifteen opens with three steps of its own, a workspace `versions`, a Bind of it on a gateway `versions` that offers version 2 alone and expects `{"bound": {"version": 2}}`, and the close of that gateway; the suite is `run` as on the default branch. The changed files are a copy in scratch, made by one `jq` line a file, and stand under `~/research/outside/fixtures-changed/files/`; no file of the tree is changed on the branch.

| | way 1: `run_asking`, the files as they stand | way 2: `run`, fifteen files changed |
|---|---|---|
| pinned build, `fixtures-version-2`, each of 83 files alone, verdicts not the directory's | 0 (15 under `run` today) | 0 |
| pinned build, every arrangement of both directories (160 runs, 1,413 verdicts) | 0 | 0 |
| scripted provider, seven modes by three sets, every arrangement with every ordered pair | 0 (228 under `run` today) | 0 |
| tip's real build, every arrangement (1,413 verdicts) | 0 | 0 |
| the whole directory's report against today's, byte for byte | the same in 25 of 25 | the same in 9 of 9 (seven scripted modes, pinned, tip) |
| the default branch's own test of version 2's directory on a real build (`every_case_of_version_2_that_a_real_build_serves_passes_on_it`) | not touched | passes over the changed files |
| tests of the conformance crate that fail and would be rewritten (of 350, `--no-fail-fast`) | 8, where `run` itself asks: 4 of `tests/suite.rs`, 2 of `tests/version_2.rs`, 1 each of `tests/version_2_checks.rs` and `tests/through_client.rs` | 10: 3 of `tests/suite.rs`, 7 of `tests/version_2.rs` |
| lines | `suite.rs` +88 -1 | 45 lines in 15 case files, no line of the suite |
| a case file written later | holds without a thought | holds only where its author adds the three steps, or a rule of the loader asks for them |
| what a run sends more | one Bind behind the last case, only where a failed case needs to know | one gateway and one Bind in each of the fifteen files, in every run |

The ten tests of way 2: `a_case_stopped_ahead_of_its_first_step_stays_failed_and_one_stopped_at_a_statement_does_not`, `a_failed_case_stays_failed_where_the_build_serves_its_version_or_no_answer_told_of_it`, `an_answer_to_a_bind_that_never_came_to_the_choice_of_the_version_tells_of_none` (`tests/suite.rs`, which take `end-denied.json` and `own-note.json` as their files with no word on the versions); `a_report_lists_each_version_that_a_failing_case_bound`, `a_wrong_answer_to_a_capture_fails_its_case_at_that_step`, `a_wrong_answer_to_a_reach_fails_its_case_at_that_step`, `a_wrong_answer_to_a_write_fails_its_case_at_that_step`, `each_case_of_version_2_fails_on_a_provider_with_one_planted_fault`, `no_case_file_moves_a_user_s_statement_by_a_write`, `the_loader_holds_an_own_memory_to_its_reader` (`tests/version_2.rs`, which count steps or hold a file to its first Bind). Five of the ten fail because the changed files now tell of the versions by themselves and the test holds today's verdict (the three of `tests/suite.rs`, and the last lines of the tests of a wrong answer to a `write` and to a `capture`, which hold `write-on-version-1.json` and `capture-on-version-1.json` alone to `fail`); five fail for the three steps in front (a step's number, a file's first Bind, the form of a step as the test reads it). On the real providers no verdict moved.

**What I would choose.** Way 1, since it holds for files not yet written and leaves the files and what each run sends as they are; the two ways touch about as many tests (8 and 10). Way 2 is the one to take if the suite's rule "a failed case whose versions no answer told of stays failed" is to stand word for word, and then a loader rule (a file that sends a request of version 2 holds a Bind that offers version 2 alone) keeps later files to it. The second prototype (`OUTSIDE-explore-rule-between-two-cases`) is apart from this choice.

**Limits.** Way 2 was run through the arrangements and the crate's tests, and one test of the daemon's crate; the daemon crate's other tests that read version 2's directory (`portable_gateway`, `portable_build`) were not run over the changed files, nor was the tool mode. The fifteen are the files that moved on the pinned build; a later build of version 1 alone with other seeds may move others.

**The commands.** The changed copy, for each of the fifteen files `f`:

    jq '.steps = [{"workspace": {"name": "versions"}}, {"bind": {"gateway": "versions", "workspace": "versions", "principal": "p", "host_session": "s", "versions": [2], "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {"version": 2}}}}, {"close": {"gateway": "versions"}}] + .steps' crates/portable-conformance/fixtures-version-2/$f.json > <copy>/$f.json

then the arrangements of the first request with `H427_V2_DIR=<copy>` in front (88 s scripted in release, 36 s pinned, 58 s tip), and, with the fifteen copied over the tree's files and taken out again by `git checkout`, `cargo test --locked -p portable-conformance --no-fail-fast` and the daemon crate's test named above. The records: `~/research/outside/fixtures-changed/` (the tables of the three studies, the fifteen files, the two test logs).
