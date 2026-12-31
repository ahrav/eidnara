OUTSIDE use: two failing tests and four prototypes: the plan of eval:compare holds a workflow and its labels to the rule of a pair (14 of the 20 slips refused), the report says what no step held, a command makes a pair, and the refusals name what the form takes

## What I need

Nothing. This is an outside seat's finding for the lead: two failing tests and four prototypes for the findings `OUTSIDE-use-pair-held-by-no-command`, `OUTSIDE-use-labels-held-to-form-alone` and `OUTSIDE-use-workflow-form-in-no-document`.

## What I have

Seat h452 (use, ergonomics; statement O6.1), host x86_64, 31 December 2026. Branch `eid-outside/eid-1/outside-h452-ergonomics`, cut from the default branch at `0c8b9e4804`; no pull request.

**The failing test** (`26794e9e84`, `packages/e2e-tests/scripts/eval-compare.test.ts`, 26 lines): "refuses in its plan a workflow whose aged project last settled another value than the labels require". The aged project settles the labels' value and then goes back to 40212, which the labels list as replaced there. At the default branch:

```
$ bun test scripts/eval-compare.test.ts -t "refuses in its plan"
error: expect(received).toBe(expected)
Expected: 1
Received: 0
(fail) eval:compare > refuses in its plan a workflow whose aged project last settled another value than the labels require
```

**The prototype** (`412cecb35f`; 8 files, 466 lines added and 10 removed, of which 146 are `src/ab-eval/file-pair.ts`, 232 its test and 27 changed lines of `docs/evaluator.md`). `checkFiles(workflow, labels)` reads the two files together. A file has no place for a value's role, so a turn counts for a task by the labels' values that it shows, as a whole word in the user's text, in a text step or in a log that a `bash` step prints, which is how `checkPair` reads a turn. `--plan`, which starts nothing and is given `--labels` already, prints each ground on a line that opens `pair:` and repeats no value, and ends at status 1 where there is one. A run still opens no label. For a pair that it accepts the plan prints the digests of the two projects, which are those of the manifest's `evidence`, so a report can be held to a plan.

```
$ eval:compare ... --plan          (state P02: the aged project never settles the current owner)
cell h452-own, fresh: none, keyed
cell h452-own, aged: none, keyed
fresh: 3 sessions, 12 turns an arm, 5 of them probes
aged: 6 sessions, 19 turns an arm, 5 of them probes
pair: aged: no turn ahead of owner and no file shows the value that the labels require
pair: behind any earlier value, the aged project does not show the values of owner turn for turn as the fresh one does
(status 1)

$ eval:compare ... --plan          (the generated pair of seed 7, tier xs)
fresh: 3 sessions, 62 turns an arm, 16 of them probes
aged: 6 sessions, 80 turns an arm, 16 of them probes
pair: both projects show the labels' values alike ahead of each task; projects fresh 86e8d2dce96ec1d0d271d9f8dbff8f4d3afe65543d1b94391f71a973b7b5ab57, aged 85dd67c6ad5568972683a992a26e2373545ca87fca91d69c60ee0357f12a81a6
(status 0; the report of that pair's run states the same two digests under evidence)
```

The grounds: labels of another workflow or of other tasks; an aged project with no more sessions or turns than the fresh one; a fresh project that is a run of the aged one's turns; a file of the fresh project that differs in the aged one; a prompt that shows one of its task's values; a required value that no turn ahead of the task and no file shows, or that the last turn showing one of the task's values does not show; a replaced value of an age that its project does not show ahead of the task; an `entry` that is not the stage at which the required value is last shown; and an aged project that does not show a task's values turn for turn as the fresh one does, behind any earlier value.

**What it catches, measured.** `bun outside-h452/check-states.ts <work>`, and the last column of `OUTSIDE-use-tasks-table-1`:

- of the 12 slips of the pair, 10: P01, P02, P03, P05, P06, P07, P08, P09, P10, P12;
- of the 8 slips of the labels, 4: L02, L03, L04, L06;
- no false refusal on the seat's sound pair or on 80 pairs of the generator (tiers `xs` and `s`, seeds 1 to 20, the histories `{1, 6, 2, 1}` and `{2, 9, 3, 2}`), 2.5 s for the 80. `checkFiles` takes 11 ms on the generated workflow of the tier `xs` (875 kB), 21 ms on one of the tier `s` (2.3 MB) and 255 ms on one of the tier `m` (16.7 MB), each measured once. Its first form built the whole-word rule's expression for every turn and value and took 1.2 s on the tier `s`; a plain search now ends most turns ahead of it (the commit behind the three prototypes).

**What it does not catch, and why.** P13: a later value that a project settles in a turn which shows no value of the labels ("The h452 ferry port is now 48213."). P01 is the same slip in words that name the old value, and is caught by them alone. L01: a replaced value that the labels leave out. L05: labels that state nothing settled for a task that the projects settle. L07: the labels of two tasks under each other's id. Each needs to know which turn is about which task, and the file form holds that nowhere by design (#2027, row 4). `checkPair` knows it from a generated pair's facts. So the check closes what two hand-written files can show, and the whole statement "the same current facts" stays held for generated pairs alone. P11 (other commit dates) it leaves, since the form allows it and the report names it; L08 (a stratum of any text) needs a ruling on whether a stratum is free.

**What a ticket would still decide.** (1) Whether a run of record (`--kind`) should refuse to start on files that its own plan refuses; the prototype leaves a run as it is, so an operator who skips the plan gets no word. (2) Whether the two digests that the plan prints should be asked back by the run (`--pair <fresh>,<aged>`), which would tie a run to a held pair with no label in the run's process. (3) The repository's own invented workflow has one project at both ages (`src/ab-eval/invented-harness.ts`), so its plan now ends at status 1; the plan's own test took a pair of that kind and I gave it a sound one (4 sessions, 6 turns); no other test plans. (4) A command for the generator, so that P13 and the three slips of the labels have a road on which they cannot be made. (5) Which whole-word rule the check takes. It takes the generator's, as `checkPair` does (`carries` of `src/ab-eval/world.ts`: either case, and a hyphen beside a value makes it part of a longer word), and the scoring step grades by another (`docs/evaluator.md`: byte for byte, in the same case, with `_` and no hyphen as part of a word). The two agree on every value of the generator and of my kit; a hand-written value in another case would count for the check and not for the grade.

**Checks I ran with it.** `bun run check:repo` at the prototype's commit: status 0 in about 10 min (the comment markers, the type checks, the lints, the tests of six packages and of `scripts/` with 0 fail, among them `packages/e2e-tests` with 1296 pass, 18 skip, 0 fail, and the builds). `bun scripts/check-doc-anchors.ts origin/main`: no citation fails. The lint of `packages/e2e-tests` prints 28 warnings, as at the default branch, none in a changed file. I did not run the Rust lanes: no Rust file changed.

**Limits.** A prototype: its sentences and its place in `--plan` are a proposal. It was held against my own slips, which I wrote before it and then used to shape it, so 14 of 20 is no measure of what it catches of an author's slips at large.

**A second, smaller prototype: the report says what it does not know** (`758d269130`, `crates/eval-core/src/compare_report.rs`, 2 lines, and the stored report of the invented run, 1 line). A run of record made at the default branch would print "So the records of a cell state equal inputs and the same tasks" over a pair that nothing held. The report's `Limits` gain one line: "Neither the run nor this step holds the fresh and the aged project to the same current facts, or the labels to what a project says: a figure that differs between the two ages can be of the workflow or of its labels." It is true with and without the plan's check, since a report cannot know whether a plan was read. `cargo test -p eval-core --locked --test compare_report`: 11 passed; `cargo test -p daemon --example eval_runner --features eval-runner --locked a_run_is_reported`: 1 passed; `cargo fmt --all -- --check`: status 0. I ran no clippy lane for it. The stored report of the repository's invented run itself reads "fresh against aged: equal in time, permissions, evidence, model, budget, the words of the tasks" for both of its harnesses: its two ages are one project, slip P07.

**A third prototype: a command for the generator** (`5eedd58b79`; `packages/e2e-tests/scripts/eval-compare-pair.ts`, 92 lines, its test of 120 lines, one script in `package.json`, four sentences of the two documents). It is item (4) above, made so that it can be weighed:

```
$ bun run eval:compare:pair --id h452-generated-xs-7 --commit-date 2026-12-31T12:00:00Z --out <dir>
{"workflow":"<dir>/workflow.json","labels":"<dir>/labels.json","projects":{"fresh":"86e8d2dce96ec1d0d271d9f8dbff8f4d3afe65543d1b94391f71a973b7b5ab57","aged":"85dd67c6ad5568972683a992a26e2373545ca87fca91d69c60ee0357f12a81a6"},"arguments":{"seed":7,"tier":"xs","components":16,"history":{"sessions":1,"turns":6,"replaced":2,"others":1},"id":"h452-generated-xs-7","commit_date":"2026-12-31T12:00:00Z"}}
```

The two files are byte for byte those of my own program for road 1 (`cmp`), and the two digests are those that the report of that pair's trial states under `evidence` and that the plan prints. So with the three prototypes a report can be held to a pair by two digests, a second person can make the pair again from one line, and a pair made this way cannot hold P13, L01, L05 or L07. Its refusals are one line each and write nothing: a file that stands, a flag that is absent, a tier outside the five, a history of other than four counts, and for the generator's `aged_not_longer` the cure beside the word: "give --history one session or more, and a replaced or an others count above 0" (on a grid of 1,920 histories of the tiers `xs` and `c` with one session or more, that ground came 120 times and only with both counts at 0). `bun run check:repo` at this commit: status 0, `packages/e2e-tests` 1299 pass, 18 skip, 0 fail. What it leaves to a ticket: whether the manifest should state the arguments, and the names of the flags.

**The three together, once** (`outside-h452/results-prototype/road-1/`). `bun run eval:compare:pair --id h452-generated-xs-7 --commit-date 2026-12-31T12:00:00Z --out <dir>` printed the line above; `--plan` over the two files ended at status 0 with `pair: both projects show the labels' values alike ahead of each task; projects fresh 86e8d2dc..., aged 85dd67c6...`; the trial with OpenCode, `none` and `keyed`, ended at status 0 in 1 min 55 s; its report states `evidence: ... value project (aged 85dd67c6..., fresh 86e8d2dc...)`, the figures of the default branch's run of the same pair (`none` 5/16, `keyed` 9/16 at both ages), and under Limits the new line. An operator who writes none of the three files by hand now has a pair that the rule accepted, a plan that says so, and a report that can be held to both by two digests.

**A fourth prototype, for the finding `OUTSIDE-use-workflow-form-in-no-document`: the refusals name what the form takes** (`4595bbaedd` six failing rows in the table of refusals of `src/ab-eval/workflow.test.ts`; `993a3ac585` the change in `src/ab-eval/workflow.ts`). The same walk by the refusals alone then reads (`outside-h452/results-prototype/learn-with-prototype.txt`):

```
try 07  eval:compare: workflow file: $.outcome.rule is not a rule of the form, which is `whole_word`
try 15  eval:compare: workflow file: $.tasks holds no task
try 22  eval:compare: workflow file: $.projects.fresh.sessions does not ask every task once: "port" is asked 0 times; a turn {"task": <id>} asks a task
try 25  eval:compare: workflow file: $.projects.fresh.sessions[0][0].steps[0].tool is not a tool of the form: `read` with a `path`, or `bash` with a `command` and a `description`
```

The files that the reader accepts are the same but for the file with no task: the old and the new condition on the asks hold for the same files, and the 69 rows that stood pass with the 6 new ones. `bun run test` of `packages/e2e-tests` at `993a3ac585`: 1323 tests, 0 fail; the type check and the lint as before; `bun run check:repo` whole at the branch's head behind it: status 0, 0 fail.
