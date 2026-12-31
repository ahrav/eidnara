OUTSIDE explore: a gateway whose Reads through a reached alias carry no label passes both test targets that run the case files, 441 tests; of the six targets that I ran, two tests of the workspace lifecycle alone reject it; a comparison answer by answer over the 83 files that both runners pass rejects it too

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h465 (explore, fields), host x86_64, default branch at `77cc66a206`, branch `eid-outside/eid-1/outside-h465-fields` at `9956e93e39`. It follows the request OUTSIDE-explore-words-drawn: there the scripted provider and a real build answered all 83 case files that both pass alike. This request asks what holds them to that, and shows one wrong build that nothing over the case files holds.

**What a file's own judging lets through.** I planted 18 faults in a provider's answers, one at a time, each a change of one member in every answer that holds it (`Fault` and `Planted`, `crates/daemon/tests/portable_build/outside_h465.rs`), and ran every case file on the scripted provider with each.

```
PATH=/opt/node/line-24/bin:$PATH H465_OUT=$OUT TMPDIR=$SCRATCH cargo test --locked -p daemon --test portable_build outside_h465_the_planted_faults
```

`test result: ok. 1 passed … finished in 10.37s` for the first table, `9.08s` for the second; the lines stand in `outside/h465/records/planted.tsv` (1,197 lines) and `planted-runs.tsv`.

In 1,197 pairs of a fault and a file the fault changed an answer. In 262 of them the case still passed: no expectation of the file and no rule of the run holds the changed member there. By fault, the files that pass with it, and of those the files that the tip's build passes too:

| fault (in every answer that holds the member) | `fixtures` | of them joint | `fixtures-version-2` | of them joint |
| --- | --- | --- | --- | --- |
| a Find's result loses its label | 40 of 42 | 32 | 64 of 69 | 36 |
| a Read's content loses its label | 28 of 30 | 25 | 52 of 56 | 28 |
| a Find's results stand in the reverse order | 14 of 21 | 9 | 20 of 22 | 12 |
| a Find's `complete` is said as `partial` with `scan_bound` | 2 of 47 | 2 | 7 of 79 | 1 |
| a Find's `current` is said as `stale` | 2 of 46 | 2 | 4 of 74 | 1 |
| a Read's source kind or lineage is another | 0 of 30 | 0 | 10 of 56 | 0 |
| a Read's category or rationale is another | 0 of 30 | 0 | 4 of 56 | 0 |
| a Find's last result is left out | 0 of 44 | 0 | 1 of 79 | 0 |

The other eight faults pass in no file (another principal in a Bind's scope, a further version in a refusal's list, an author left out of a Find's result or of a Read, `missing` said as `denied`, `unavailable` said as `missing` or as `denied`, `changed` naming the next revision). One file that fails is enough to fail a run, so the second table asks of each fault whether a whole run passes, on the scripted provider that lists what this commit's gateway lists (`ScriptedProvider::both_versions()`: no `write`, no `capture`, no `host_references`). Every fault that changes an answer fails the run of each directory, with one exception, word for word from `planted-runs.tsv` (directory, fault, the report's `passed`, cases passed, failed, not served, cases with a changed answer):

```
v2	ReadLabelDropped	true	41	0	42	28
```

No case file of `fixtures-version-2` states the label of a Read's content: `rg -l '"labels?"' crates/portable-conformance/fixtures-version-2/*.json` names one file, `capture-of-an-alias-binding.json`, which states the `labels` of a Find through an alias and of no Read. In `fixtures` two files state a label, `label-inferred.json` and `label-cautioned.json`; a real build is not served the second, so on a real build one file, of a version 1 binding, holds every label of that directory. Further members hang on one or two files of version 2's directory under what this build lists: a Find's label on one (`capture-of-an-alias-binding.json`), a Read's `unavailable` on one (`coverage-of-each-source.json`), and a Find's order on two.

The same faults confined to one situation each, a version of the binding and a class of the source (`memory` under version 1 and under version 2, an alias under version 2, `host_records` under each), on the same scripted provider (`outside_h465_the_planted_faults_by_situation_that_a_whole_run_passes`, 35.27 s; `outside/h465/records/planted-situations.tsv`): 54 pairs of a fault of a Find or a Read and a situation change an answer in some run, and in 6 of them the run of neither directory fails. The six: a Find's label on `memory` under version 2, a Read's label on `memory` under version 2, a Read's label through an alias, and the order of a Find's results in three situations, which the contract leaves to the provider. Six more pairs are held by one file alone: a Find's label through an alias (`capture-of-an-alias-binding.json`), a Find's order through an alias (`four-workspaces.json`), a Find's `unavailable` on `memory`, through an alias and on `host_records` under version 2 (`end-of-an-alias.json`, `coverage-of-each-source.json`, `host-records-change-between-finds.json`) and a Read's `unavailable` through an alias (`coverage-of-each-source.json`). So of the members that the contract gives a meaning, the label is the one that the served case files hold in no situation of version 2 but one.

**The wrong build, on a real build of the tip.** The contract gives the label weight: `docs/portable-contract.md:1728` says that a memory which an integration commits "has the label `inferred` from its write on", and line 1233 tells a client to "show the caution with it". Two tests wrap the tip's real build in the planted provider and run the standing run of version 2's directory on it, `version_2::passes_but_for_the_operations_it_does_not_list`, the body of `every_case_of_version_2_that_a_real_build_serves_passes_on_it`, which panics where a case's result is not the one it pins:

```
PATH=/opt/node/line-24/bin:$PATH TMPDIR=$SCRATCH cargo test --locked -p daemon --test portable_build outside_h465_a_real_build_whose
test outside_h465::outside_h465_a_real_build_whose_reads_carry_no_label_passes_the_standing_run_of_version_2 ... ok
test outside_h465::outside_h465_a_real_build_whose_reads_of_an_alias_carry_no_label_passes_every_standing_run ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 90.49s
```

- A build whose every Read carries no label: the standing run passes, with an answer changed in 30 of its 85 cases (the 83 files and two cases of its own). Of the standing tests over the case files one sees this build: `the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build`, which compares seven files answer by answer, and in one of its three files of this directory an answer changed (`shared-case-2-in-a-repository.json`).
- A build whose Reads through an alias that a `reach` mapped carry no label: the standing run passes, with an answer changed in 13 cases, and no answer changes in a file that the comparison of the shared cases carries, since the lane's runner sends no `reach`. Version 1 has no `reach`, so the run of `fixtures` does not meet the fault.

The planted provider stands for a wrong build; the gateway of the tip is not wrong here. Both runners label alike today in every one of the 83 files.

**The same fault in the gateway's own code.** To see what the repository's other tests hold, I made the second wrong build real: one line of `crates/portable-gateway/src/read.rs` (`compare`, line 213), kept as `outside/h465/mutant-no-label-through-an-alias.patch` and applied in the working tree alone:

```
-            label: caution,
+            label: if source.is_own { caution } else { None },
```

What each run printed on that build (`outside/h465/records/mutant/`):

```
cargo test --locked -p daemon --test portable_gateway --test portable_build --no-fail-fast -- --skip outside_h465
     Running tests/portable_build.rs
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 11 filtered out; finished in 69.71s
     Running tests/portable_gateway.rs
test result: ok. 383 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 101.87s
cargo test --locked -p portable-gateway -p daemon --test one_decode --test root_parity --test workspace_lifecycle --test portable_isolation --no-fail-fast
     Running tests/portable_isolation.rs
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.78s
     Running tests/workspace_lifecycle.rs
test isolation::a_new_binding_and_an_alias_are_served_the_shared_records_alone ... FAILED
test isolation::every_other_reader_reads_the_same_bytes_behind_each_act_on_one_workspace ... FAILED
test result: FAILED. 227 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 46.36s
cargo test --locked -p portable-gateway --lib
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.37s
```

So both test targets that run the case files pass whole on the wrong gateway: the 58 standing tests on a real build and the 383 of the gateway library over a fixture daemon, `conformance.rs` and `reach.rs` among them, 441 together, beside 34 of `portable_isolation` and the gateway crate's own 45. Two tests of the workspace lifecycle's isolation set reject it (`crates/daemon/tests/workspace_lifecycle/isolation.rs:465`, where a reader through an alias is held to another reader's provenance: `left: {"lineage", "scope", "source_kind"}` against `right: {"label": "inferred", …}`). The repository is told, then, by a test outside the conformance suite. A second team that holds a provider or a host of its own to the published case files, which is what the shared fixtures of O4.4 are for, is not told: it has the case files and none of those two tests. The prototype's two tests fail on the wrong gateway (`test result: FAILED. 0 passed; 2 failed`): the comparison names 13 files with the Read at which the build parts, and `label-through-an-alias.json` does not pass. With the line put back, the two isolation tests and the prototype's pass again.

The first wrong build, made real the same way (`outside/h465/mutant-no-label-under-version-2.patch`: `label: if source.shared_scope.is_some() { None } else { caution }`, no label on a Read of a version 2 binding), is rejected by eleven tests of three targets and by no test that holds a case file to its own expectations. Of `portable_build` 2 of 58 fail, `shared_cases::the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build` and `resumed::a_task_reaches_a_persons_own_record_under_her_name_alone`; of `portable_gateway` 4 of 383, `own::a_result_and_a_read_answer_the_three_stored_values` and three of `live_question`; of `workspace_lifecycle` 5 of 229. The runs of the directories pass: `every_case_of_version_2_that_a_real_build_serves_passes_on_it`, `version_2s_cases_give_the_same_results_through_a_program_on_a_real_build`, and the gateway library's own run of the case files. So the comparison of the seven shared files is the one test over the case files that told, as the planted provider had shown.

Two more one-line faults, of a Find's label (`crates/portable-gateway/src/find.rs:918`, `label: keyed.caution`; the patches `mutant-find-label-*.patch`), complete the square, and each went as the planted provider's tables had it:

| the label is left out of | a Find's results | a Read's content |
| --- | --- | --- |
| the binding's own memory under version 2 | the runs of the case files pass; 23 tests fail: 2 of `portable_build` (the comparison of the shared cases and the generated lane), 17 of `portable_gateway`, 4 of `workspace_lifecycle` | the runs of the case files pass; 11 tests fail (2, 4 and 5), the comparison of the shared cases among them |
| a reached alias | the case files tell: `every_case_of_version_2_that_a_real_build_serves_passes_on_it`, the same through a program, and the library's `conformance` run fail, with 20 more tests (2, 19 and 2 of the three targets) | both targets that run the case files pass, 441 tests; 2 tests of `workspace_lifecycle` fail |

Of four ways to lose a label, the case files' own expectations tell one (one file states the `labels` of a Find through an alias), tests that hold a build to the scripted provider answer by answer tell two more, and the fourth is told by the isolation set alone.

The prototype stands on the branch as tests of `crates/daemon/tests/portable_build/outside_h465.rs`. It adds no production line. All twelve tests of the file pass together: `test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 90.67s` (the seven that write records do nothing where `H465_OUT` is unset).

1. The scoreboard and the ledger in one test, `outside_h465_both_runners_answer_each_shared_file_alike_and_each_word_is_drawn_from_both_or_listed` (49.03 s alone, two runs on a real build). The scripted provider and a real build of the commit run both directories behind the recorder. It asserts that each of the 83 files that both pass is answered alike, statement by statement and answer by answer, with names in the place of handles, keys, revisions and work ids; a key and a revision of the host's own (`host_records`, `host_references`) stand as they are. And it asserts that each of the 64 words is drawn from both runners by a file that both pass or stands in the list `NOT_JOINT` with its reason: 38 drawn, 26 listed. It fails where a listed word is drawn from both (the change that brings a real build to a word takes it off the list), where a word is neither, and where an answer holds a word that the list of 64 lacks.
2. The scoreboard's own control, `outside_h465_the_comparison_parts_at_every_planted_fault_that_changed_an_answer` (11.69 s, in memory): in each of the 1,197 pairs the comparison parts, the 262 that pass their file among them. It pins `(1197, 262)`.
3. The two tests of the wrong builds above, which pin `(30, true, 28)` and `(13, false, 13)`: cases with a changed answer under the standing run, whether a file of the shared comparison changed, and the files at which the comparison over every file parts.
4. Five case files of the seat's own, `outside/h465/cases/`, and their test `outside_h465_the_case_files_of_this_seat_on_both_runners_and_on_two_builds_with_no_label` (5.53 s): `label-under-version-2.json` and `label-through-an-alias.json` state a Find's and a Read's label under a binding of version 2, on `memory` and through an alias; `read-behind-a-loss-under-version-2.json` states a Read of `memory` at a lost store under version 2, a cross that no file of the directories draws; `write-behind-a-loss.json` and `capture-behind-a-loss.json` state a `write` of `memory` and a `capture` at a lost store. All five pass on the scripted provider. The tip's build passes the first three, answer by answer as the scripted provider does, and is not served the last two. The build with no label on any Read fails the three files that state one, at steps 6, 4 and 3; the build with none through an alias fails `label-through-an-alias.json` at step 6 and nothing else.

What I would change, smallest first:

- For this one wrong build: the two label files into `fixtures-version-2`. Both runners pass them today, and they are 15 and 16 lines. Between them they state the label of a Find and of a Read, on `memory` and through an alias, under a binding of version 2, so the case files' own expectations would tell each fault of the square above: the planted builds with no label on a Find fail them at steps 5 and 3, and those with none on a Read at steps 6 and 4.
- For the class: the comparison over every file that both runners pass. It is the one check here that needs no author to foresee the member: it held all 1,197 planted changes, where the files' expectations and the run's rules let 262 through. Two roads lead to it. The recorder observes the suite's own `run`, so it carries every step that a case file can state, and wraps the two standing runs of the directories on a real build at no further run (about 180 lines for the names and the kept answers, beside a provider that hands each call on). Or the lane's runner (`crates/daemon/tests/portable_gateway/sequences.rs`), which the test of the seven shared files uses, learns `reach`, `end`, erase, delete, `write` and `capture`: today it takes 53 of the 134 files, and 52 of the 83 that both runners pass. One limit either way: the comparison stands on what the contract leaves to a provider being named or masked. Today those are handles, keys, revisions and work ids, and nothing else differs in the 83 files. The conformance crate's page lists further choices of a provider (the source kind and the lineage of a record that a `write` starts, `idle` where a case expects `work`, the order of records where scoring is the provider's), which become live in the comparison once a build serves `write` and `capture`; each then needs a name or an entry like those of the lane's `MASK`.
- Three Finds of files that both runners pass state no `sources`, so a wrong coverage word or freshness word passes there (the two faults of the table's fourth and fifth rows): `fixtures/out-of-range.json` line 14, the Find at the two upper bounds (`"limit": 32, "deadline_ms": 5000`); `fixtures/read-restart.json` line 8 with its twin by `equal_to` at line 13; `fixtures-version-2/end-of-a-binding.json` lines 12 and 24. One member each closes them: with `outside/h465/three-finds-state-their-sources.patch` (kept as a file, not applied on the branch) the cases load, both runners pass the three files, the comparison still holds 83 files alike, and the pairs that pass with a fault fall from 262 to 256; what is left of these two faults is nine pairs in six files of `host_references`.

What this leaves unestablished: the faults are planted at the provider's interface, in one member at a time and in every answer or in one situation; a real defect may change several. The count of 262 is of pairs, and one failing file fails a run, so it measures what a file holds, not what the suite misses; the two wrong builds are the measure of that. Four faults were made in the gateway's code, one line each: the first was run against six test targets of two crates, the other three against three targets; the rest of the workspace's tests and the TypeScript tests were not run against any. One host, a debug build, each test run two or three times with the same counts.
