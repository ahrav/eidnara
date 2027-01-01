OUTSIDE use: the table of the road, from the documents to a trial's page and to each thing the seat did to a run (part 1 of the result table)

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note.

## What I have

Seat h517 (use, usability; O6.4), host x86_64, 07:31 UTC onward on 1 January. Every run is a TRIAL of `eval:compare` at the default branch's `04aa09b269c69e9422a0215b43b8c2c1ea6d8fc6` (checkout clean), with the scripted model of the end-to-end package (`src/ab-eval/scripted-model.ts`) in the provider's place, a workflow and labels of the seat's own, and the repository's own harness files. No real model was called in any step; no figure of a run is a quality figure. The inputs of a payload were never needed (no payload was built; neither `inputs:fetch` nor the release's road was walked). Times are of this host (96 cores) and of one run each.

### A. The road to a first page

| # | what I did | what I typed | what I saw, word for word | time | mark |
|---|---|---|---|---|---|
| 1 | looked in the documents for the seven conditions and for the program that shows them | `git grep -i 'crossed.identit'`, `grep -c 'eval:compare' README.md` | two files, none of them Markdown; `0` | - | **stop**: `OUTSIDE-use-road-has-no-start` |
| 2 | read `packages/e2e-tests/README.md`, "A comparison of record", and `docs/evaluator.md`, "Comparison of memory means" | - | the section has no list "What you need" ("Eidnara on/off evaluation" has one, seven lines) | - | waste: the needs come one refusal at a time (rows 5, 8, 9) |
| 3 | installed | `bun install --frozen-lockfile` | `12 packages installed [917.00ms]` | 1 s | ok (the section does not name it) |
| 4 | asked the command what it needs | `bun run --cwd packages/e2e-tests eval:compare --help` | "It needs: a harness file for each harness, a workflow file, a model the provider answers for, and, for a run of record (`--kind`), the sandbox, a payload manifest for the production search route and a clean checkout." and 14 flags | <1 s | misleads a little: "the provider" is named by no flag and no sentence; it is Bedrock in `AWS_REGION`, else `us-west-2` (`providerUpstream()` of `src/ab-eval/gateway.ts`), which only the other program's list says |
| 5 | made a workflow and its labels | 164 lines of TypeScript of the seat's own (`make-files.ts`) that call `splitPair` | the README says it plainly: "No command writes a workflow file or its labels file: `splitPair` (`src/ab-eval/workflow.ts`) makes both from a pair of projects" | about 10 min of writing | **waste**: the form of a pair (`World`, its `facts`, `sessions`, `turns`, a turn's `probe`) stands in no document; I took it from a test (`tests/compare-scripted.test.ts:86-200`) |
| 6 | made the file of fixed inputs | by hand, from `GivenInputs` in `src/ab-eval/compare.ts`, where the README sends the reader | an empty file is refused one member at a time: "inputs file: $.time.pace_ms is absent" | - | ok, but see row 10 for `permissions.tools` |
| 7 | asked for the plan | `… eval:compare --harnesses harnesses/opencode.json --workflow … --inputs … --labels … --out … --plan` | "cell opencode, fresh: none, keyed, eidnara, eidnara_off" / "cell opencode, aged: none, keyed, eidnara, eidnara_off" / "fresh: 2 sessions, 9 turns an arm, 4 of them probes" / "aged: 4 sessions, 13 turns an arm, 4 of them probes" | <1 s | ok |
| 8 | **the model.** The command takes no model: it sends every call of every arm to the provider. By the lead's bound of 07:38 UTC I took the scripted peer | an 11-line starter of the seat's own (`compare-scripted.ts`) that calls `main` of `scripts/eval-compare.ts` with `upstream: scriptedModel(truth)`; every later row runs it in the place of `bun run eval:compare` | - | - | **stop by the documents alone**: a trial without a real model is reachable from a test or from one's own code, through `main`'s second argument, which no document names. With a real model the step was not walked |
| 9 | built what the first refusals named | `cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release`; `bun run --cwd packages/shm-native build:native` | without the fixture: "… is not an executable file; `cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release`"; without the addon: "the shared-memory channel cannot start here (addon_unavailable); build the addon with `bun run --cwd packages/shm-native build:native` so the Eidnara arms apply instead of failing open" | 1 min 53 s; 9 s | ok: each refusal names its cure and starts nothing |
| 10 | learned the tools that OpenCode offers under each means, which the inputs have to state | four runs with four tools stated (`bash`, `read`, `write`, `edit`), one means each | "the arm opencode-fresh-none: Error: turn 1:1 offered bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write and the inputs state bash,edit,read,write"; for `keyed` the same with `keyed_lookup,keyed_search`; for `eidnara` with `eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search`; for `eidnara_off` with `eidnara_note,eidnara_reduce,eidnara_search` | 82 s (the first, with its builds), 16 s, 24 s, 21 s | **waste**: four runs for four lists that no document holds; each refusal is exact and names one means. For Pi the same four runs: `none` passed with the four tools; `keyed` adds `mcp__keyed__lookup,mcp__keyed__search`; `eidnara` adds the four `eidnara_*` and `todowrite`; `eidnara_off` the three and `todowrite` (44 s, 8 s, 15 s, 11 s) |
| 11 | the whole trial, OpenCode, four means | the starter, `--out <scratch>/runs/t2` | 8 of 8 arms; "6 tests run: 6 passed, 32 skipped" on the build's daemon, case 1 again on the fixture daemon; `{"no_gate":["kind_not_stated"],"report":{…}}`; status 0 | 4 min 7 s (the isolation target was built ahead, 1 min 54 s) | ok |
| 12 | asked for a run of record | the same with `--kind development` | "eval:compare: a run of record needs the sandbox (passwordless `sudo` that can create mount and PID namespaces). Nothing was started." | <1 s | stop for this seat (its login is refused `sudo`); the refusal is exact |
| 13 | read the page for the seven | - | `OUTSIDE-use-whole-trial-seven-by-its-own-records` | - | **misleads**: the table of the seven is the same bytes whatever the run did |

From the documents to the first whole page: 175 lines of the person's own TypeScript, two builds, four runs that were refused for the tools, and one search each for the program and for the list. On this host the machine's part was about 10 minutes; the person's part is rows 1, 5, 8 and 10.

### B. What the seat did to a run, and what the command, the directory and the page said

The section "### Fault cases" is the same 50 lines, 12,978 bytes, sha256 `7c91b6e23eab…`, in every page of the rows below but the last two.

| run | what was done | the command's end | the run's directory | the page |
|---|---|---|---|---|
| `t1` | the first arm refused at its first task (row 10) | status 1, `broken-arm.txt` | a manifest, no record, no `isolation/` | "0 of 8 arms … left a record"; "Isolation cases: not stated"; the 45 rows (`OUTSIDE-use-page-names-seven-run-holds-nothing`) |
| `t2` | nothing: the whole trial | status 0 | 8 records, 7 isolation records | 8 of 8; six cases stand; the 45 rows |
| `t4` | a signal to the harness of the fourth arm alone (the seat's shell had the command ignore SIGINT, so this is no Ctrl-C; kept as a harness that dies) | status 1: "the arm opencode-fresh-eidnara_off: Error: the harness is not running after turn 0:0" | 3 records, `broken-arm.txt` | "3 of 8"; the 45 rows |
| `t5` | Ctrl-C as a terminal sends it (SIGINT to the command's group, default disposition) in the fourth arm | status 130, no line | 3 records, no page; the stopped arm's directory kept 356 MB (`host-data/harness-closures`: a copy of `opencode` and of `node`), which a finished arm removes; no process of the run was left | none, as the README says ("has no report") |
| `t5` by hand | the README's two lines over a copy of `t5`'s records | `eval_runner: command not found` (the README's lines name no path; it is `target/debug/examples/eval_runner`, said 290 lines above, line 346); with the path: status 0 twice | - | "3 of 8"; "### Fault cases: - not stated", as the README says |
| `t6` | `--means none` under a `TMPDIR` of 114 bytes | status 1: "the isolation target ended with 100 on build" (6 of 6 cases failed, each naming the cure) | 2 records, `isolation/` empty | "Isolation cases: not stated"; the 45 rows (`OUTSIDE-use-isolation-failed-page-says-not-stated`) |
| `t8` | the scripted model held the first task's answer for 50 s under a task deadline of 5 s | status 1: eight lines "…: 1 of 4 probes got no answer; task-001: stopped at the deadline" | 8 records, 8 rows with `censored: hard_deadline_ms`, the 24 later tasks answered | each arm: "1 of 4 tasks was stopped at `hard_deadline_ms`"; `latency`: "p95 at least 5000 ms (4 tasks, 1 stopped)"; the 45 rows |
| `t9` | SIGKILL to the daemon of the `eidnara` arm, 15 s into the arm | within a second, status 1: "the arm opencode-fresh-eidnara: Error: the host is not running after turn 1:1" | a manifest, `broken-arm.txt`, no record | "asked for and left no record: `eidnara`"; the 45 rows; the page does not print what `broken-arm.txt` holds |
| `p1` | by hand: the off arm's head says 6 stored memories | status 0 twice | - | byte for byte `t2`'s page (`OUTSIDE-use-off-arm-stored-count-by-hand`) |
| `p2` | by hand: a registry without the rows of crashes and cancellation | status 0 twice | - | 32 rows of six cases, and no sentence that two of the seven are gone. In the tree the holder catches it (`scripts/fault-cases.test.ts`: "`crashes no row`"), and a run of record needs a clean checkout; so this is the step's alone and no finding |

Two things the runs bear out that speak for the product: a daemon that is ended under an arm ends the run at once and by name (`t9`: the arm does not go on as the harness alone), and a run that is stopped at the terminal leaves no process behind (`t5`).

### C. Sentences of the documents, held against a run

| sentence | where | the run | holds? |
|---|---|---|---|
| "A run that was stopped from outside … has no report." | e2e README, "A comparison of record" | `t5` | yes |
| "Such a report has no gate object and says that the fault cases are not stated" | the same | `t5` by hand | yes |
| "Where an arm ends the run, the command starts nothing more but the two steps over the records that stand: `broken-arm.txt` holds what ended the run" | the same | `t1`, `t4`, `t9` | yes |
| "The command ends nonzero, and names the state, where a task got no answer …, where the isolation target … failed …; the report is written all the same." | the same | `t8`, `t6` | yes |
| "prints … the fault registry's rows" | `docs/evaluator.md:5037` | every page | yes; it is the whole of what the documents say of them |
| "`--help` says what it needs" | e2e README | row 4 | in part: it names neither the provider nor the fixture's and the addon's builds, which the refusals name |

No sentence of the documents was contradicted by a run. What the runs show is what the documents and the page leave unsaid.

**Records.** The branch `eid-outside/eid-1/outside-h517-usability`, directory `outside-h517/`: `own/` (the two starters and the maker of the files), `files/`, `road/` (each command's output), `runs/` (each page, the records of `t2` and `t8`, the isolation records of `t2`), `requests/`.
