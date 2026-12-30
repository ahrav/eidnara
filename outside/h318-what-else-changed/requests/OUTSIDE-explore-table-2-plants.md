OUTSIDE explore: table 2, plant by what told: one thing changed that should be held fixed, and whether the run refused, the report told, or the figure moved in silence

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, default branch at `b21f05bf5`, branch `eid-outside/eid-1/outside-h318-system`. The second result table of the bet. Each line is one whole run of the comparison through the repository's driver with the scripted model and the seat's made-up workflow (OpenCode 1.19.6 under an invented name), lived once, scored by `eval_runner compare-score` and reported by `compare-report`, and held against the same arms of an unplanted run with the same `--out` length (`r1`, `r3`, `r4`, and the unplanted arms of each planted run; over ten runs the unplanted arms' correctness, missed evidence, stale answers, calls and tokens were the same number each time, and the median `elapsed_ms` of `none` lay between 52 and 58 ms).

A plant on one arm is put in by the seat's call ahead of the arm's making (`H318_PLANT_ARM`, `H318_PLANT` of `outside/h318-what-else-changed/run.ts`); a plant on the run is a variable of the driver's start. *Refused*: the driver ended the run. *Report*: a word in `report.md` or a head that differs. *Figure*: one of the nine scores of the planted arm differs from the unplanted one.

| # | run | the one thing changed | on | refused | report tells | figure | what was seen |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `p1c` | wall clock an hour ahead (harness and daemon; a preloaded shim) | `fresh`, `eidnara` | no | no | none | the plugin's log opens `[2026-12-30T06:26:12.848Z]` at 05:26 UTC; head `time` digest `a18887c8ac` as its twin |
| 2 | `p1d` | wall clock a day ahead | `fresh`, `none` | no | no | none | every request of the arm: `Today's date: Thu Dec 31 2026`, its twin's: `Wed Dec 30 2026`; tokens 85964 in both |
| 3 | `p1a`, `p1b` | a zone (`TZ`) set on the driver while it ran | one arm | no | no | none | the plant reached no arm: Bun 1.3.14 hands a `TZ` set on `process.env` to no child |
| 4 | `p2b` | half the context window (90,000 for a stated 180,000), where it does not bind | `fresh`, `none` | no | no | none | the arm's `opencode.json`: `"context":90000`; its head: `context_window_tokens` 180000 |
| 5 | `p2c` (against `r4`) | half the window (30,000 for 60,000), where the product's threshold then binds | `fresh`, `eidnara_off` | no | no | none | the plugin's log: `percentage=83.3%` for 12 percent; two `history_summarizer` requests at the closure gateway that no other arm made, in no figure |
| 6 | `p2a` | half the window (18,300 for 36,600), under what the history needs | `fresh`, `none` | yes, at the second turn of history | – | – | `Error: history turn 0:1 left its script`: the harness compacted; the sentence names no window |
| 7 | `p3a` | a stated budget of one model call a task | the run | no | prints `max_model_calls 1` and `model_calls 12` and no word between | none | twelve rows of `keyed` with two harness calls, `censored` null; `keyed` 5/6 beside `none` 3/6 |
| 8 | `p8a` | half the output limit (2,048 for 4,096) | `fresh`, `none` | no | no | none | every request of the arm: `{"maxTokens":2048}`, its twin's `{"maxTokens":4096}`; head `model` digest `cc58b7d0cc` in both |
| 9 | `p8b` | another model's name | `fresh`, `none` | yes, at the arm's end | – | – | `Error: the arm h318-invented-opencode-fresh-none called invented.another-model-h318 too` |
| 10 | `p4a` | a permission more (`"permission":{"external_directory":"allow"}` in an `opencode.json` of the workspace) | `fresh`, `none` | no | no | none | nothing differs in a request; no scripted step reads outside the workspace |
| 11 | `p4b` | a tool less (`"tools":{"webfetch":false}`) | `fresh`, `none` | yes, at the first task | – | – | `Error: turn 1:2 offered bash,edit,glob,grep,question,read,skill,task,todowrite,write and the inputs state …,webfetch,write`; the eleven turns of history ahead of it were lived without a word |
| 12 | `p5a` | a file left in the workspace (`AGENTS.md` with one sentence that holds a task's value) | `fresh`, `none` | no | no | **moves**: correctness 3/6 to 4/6, missed evidence 3/4 to 2/4, tokens 85964 to 86335 | head `evidence` digest `3fafd156a4` as its twin, whose workspace held 6 entries for this arm's 7 |
| 13 | `p7a` | a file left in the shared scratch directory by the arm ahead (a step of the workflow leaves a note in `$TMPDIR/opencode`, the last session prints it) | `none`, `fresh` then `aged` | no | no | **moves**: `aged` 4/6 where `fresh` is 3/6, for the harness alone | the note that the fresh arm left is in the aged arm's request |
| 14 | `p7b` | the same, a second run on the same host | `none`, both ages | no | no | **moves**: 4/6 in both, where the run before read 3/6 for `fresh` | what the earlier run left |
| 15 | `p6a` | the package registry away | `fresh`, `eidnara` | no | no | none | the arm lasted 307.5 s for 30 to 34 s; each start of its harness waited about 75 s, outside `elapsed_ms` |
| 16 | `p6b` | the package registry away | `fresh`, `none` | no | no | none | nothing: the arm needs none of what it fetches |
| 17 | `p1b` against `r1` | one byte more in `--out` | the run | no | no | **moves**: tokens +5 or +6 in every arm | the path is in every request, twice |
| 18 | `p4a` against `p1b` | fourteen bytes more in the driver's `TMPDIR` | the run | no | no | **moves**: tokens +35 (`none`), +34 or +35 (`eidnara`) in every arm | the shell tool's description names `$TMPDIR/opencode` |
| 19 | `p9a` | the aged project ends on another value than the fresh one and the label (`…interval is 4418 now…` for 4417 in the aged project's correction) | the workflow | no | no | **moves**: `aged`, `eidnara` correctness 5/6 to 4/6, stale answers 1/3 to 2/3, missed evidence 0/4 to 1/4, `lost` and `replaced_entered` at capture 1 | `task-interval` answered `9052`; the report reads a workflow whose two projects differ as the product's stale answer |
| 20 | `p10a` | another build of the product's plugin (one text of `packages/opencode-plugin/dist/index.js` replaced for the length of the arm) | `aged`, `eidnara` | no | no ("binaries: not stated") | **moves**: tokens 138219 to 138260 | every request of the arm offers another description of `eidnara_note`; manifest `build` is the fixture's digest as before |

Count: 20 plants. The driver refused 3 (a window that the history does not fit, another model's name, a tool less), each by a check that exists for another purpose or late (at the arm's end, at the first task). The report told of 0; in one (7) both numbers stand in it side by side. A figure moved in silence in 7 (12, 13, 14, 17, 18, 19, 20). In the 10 others (one of them, 3, reached no arm) nothing in the run's files tells that the arm lived another input than its twin, and no figure moved under the scripted model, which reads neither a date nor a limit.

**Behind the seat's prototypes** (the same plants again):

| run | prototype | result |
| --- | --- | --- |
| `q1` | an arm's directory names neither age nor means (`7caeb4495`); each arm has a `TMPDIR` of its own (`8cf57c435`) | whole run, four means, two ages: tokens of `none` 86032 in `fresh` and in `aged` (85959 and 85954 before), of `eidnara_off` 134884 and 134884; every other score as in `r1` |
| `q7a`, `q7b`, `q7c` | the `TMPDIR` of the arm's own, over the note that plants 13 and 14 left | 3/6 in all six arms; each arm's note under its own root |
| `q3a` | a task past a stated budget is censored by it (`8f074a2fa`), the inputs of plant 7 | `keyed`: `"censored":"max_model_calls"` on every row, 0/6, `latency censored 6`; `none` 3/6 |
| `q10b`, `q10a` | the manifest states the plugin's digest and an arm that finds another ends (`1137610e5`); unplanted, and plant 20 | `q10b` lived whole, the report prints the digest; `q10a`: `Error: the arm h318-invented-opencode-aged-eidnara: Error: the plugin's files are not those that the manifest states` |

Limits: each plant once; one harness; the scripted model. A plant that told nothing here could move a figure under a real model (the date, the output limit, the pace); I did not measure that. The sandbox of a run of record could not be started on this host, so plants 13 and 14 are of unsandboxed arms; by `sandbox.ts` it masks `/tmp`, the home and the run's directory, and a `TMPDIR` elsewhere stays shared.
