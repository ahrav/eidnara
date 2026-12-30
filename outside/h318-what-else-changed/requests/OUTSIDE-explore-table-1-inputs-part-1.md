OUTSIDE explore: table 1 (part 1 of 2), every input of an arm laid side by side: requests, clock, budget, model

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), 4 hours from 04:54 UTC on 30 December 2026, host x86_64 (`uname -m`; 96 cores), default branch at `b21f05bf5`, branch `eid-outside/eid-1/outside-h318-system`. This is the first of the two result tables that the bet asked for: input by row. Part 2 holds permissions, evidence, environment, order, what an arm inherits, and the two ages. Table 2 (plant by what told) is `OUTSIDE-explore-table-2-plants.md`.

**The run behind it.** `r1`: the comparison of memory means of `docs/evaluator.md`, lived whole through `compare()` of `packages/e2e-tests/src/ab-eval/compare.ts` with the repository's scripted model, a made-up workflow of six tasks (`outside/h318-what-else-changed/world.ts`; its fresh and aged project state the same current facts), the tracked harness file of OpenCode 1.19.6 under an invented name, the debug `direct_host_fixture` (sha256 `e1a06706…`), the means `none`, `keyed`, `eidnara`, `eidnara_off`, the ages `fresh` and `aged`: 8 arms, 262 requests at the arms' gateways, 247 s. The seat's three calls in `runArm` (commit `c57fe9a2e`) wrote down each request whole, each process below the driver, and each arm's directories. Run `r2` is the same under `strace -f`; `r3`, `r4` are it again for the spread; `qpi` is Pi 1.10.0 (lived behind the seat's two prototypes of the place and of `TMPDIR`). `bun outside/h318-what-else-changed/table.ts <out>` prints the side-by-side from which the cells below are copied; the files stand under `~/research/outside/` and on the branch.

**The classes.** *equal*: the same in the four means of a cell. *by design*: differs as the row's name says. *should not*: differs beyond what the row's name says. *not recorded*: no manifest, head, row or report holds it (whether it differed in this run or not). Fresh cell unless a line says otherwise; the aged cell gave the same classes.

| input | none | keyed | eidnara | eidnara_off | class | where a run's file states it |
| --- | --- | --- | --- | --- | --- | --- |
| **The bytes of the requests** | | | | | | |
| system text of the agent's requests, bytes | 9813 | 9815 | 19129 | 19137 | by design between the harness alone and Eidnara's guidance (9.3 KB, also with memory off); the 2 and the 8 bytes are the arm's name: should not | nowhere |
| the same, digest as sent | 938c179648 | db7b4b510d | ca1ae32113 | 59dc727731 | should not: four arms, four texts | nowhere |
| the same without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | aa65a64048 | aa65a64048 | by design | nowhere |
| the arm's directory in the system text (`Working directory:`, `Workspace root folder:`) | `…/arms/0-fresh-none/work` | `…/0-fresh-keyed/work` | `…/0-fresh-eidnara/work` | `…/0-fresh-eidnara_off/work` | should not: names the age and the means to the model, and its length is in `tokens` (`OUTSIDE-explore-arm-named-in-every-request.md`; prototype `7caeb4495`) | nowhere |
| the run's `--out` in every request | the same | | | | equal in a run; one byte more adds 5 tokens to every arm (ten runs) | nowhere |
| the driver's `TMPDIR` in the shell tool's description (`Use <TMPDIR>/opencode for temporary work…`) | `/data/tsw/tmp` | the same | the same | the same | equal in a run, the operator's; 14 bytes more add 35 tokens to every arm | not recorded |
| `Today's date:` in the system text | Wed Dec 30 2026 | the same | the same (twice: Eidnara's guidance holds its own) | the same (twice) | equal in this run; the arm's own clock | not recorded |
| tools offered | 11 | 13 (`keyed_lookup`, `keyed_search`) | 15 (four of Eidnara) | 15 | by design; held against the inputs at each task, not at a turn of history | head `permissions` digest; a refusal names them |
| `inferenceConfig` of every request, every caller | `{"maxTokens":4096}` | the same | the same (the product's capture too) | the same | equal | head `model` states `output_tokens` as asked, not as sent |
| `additionalModelRequestFields`, other members | none | none | none | none | equal | nowhere |
| model in the request's path | `invented.scripted-model-h318` | the same | the same | the same | equal; the driver refuses another name at the arm's end | head `model` |
| the agent's requests: count, bytes (history and tasks) | 20; 680,742 | 26; 925,624 | 20; 1,082,221 | 20; 1,071,696 | by design (keyed: one search a task; Eidnara: guidance, four tools, the block) | head `run.work_turns` (history, estimated); rows (tasks) |
| the harness's title call | 2; 4,876 bytes | the same | the same | the same | equal | in no row (it is no task's) |
| the product's own calls | none | none | 17 `memory_capture` at the main gateway, 216,995 bytes | none | by design | rows: `product_calls` of a task; those behind history in no figure |
| **The clock** | | | | | | |
| arm started, UTC | 05:10:18.6 | 05:10:29.5 | 05:10:40.5 | 05:11:14.6 | by the order of the arms | not recorded (`started_at` of the manifest is not written: "start: not stated") |
| arm lasted, s | 10.9 | 11.0 | 33.9 | 19.9 | by design (the wait for the daemon's work) | not recorded |
| from one turn's first request to the next turn's, median ms (stated `pace_ms` 0) | 72 | 101 | 869 | 357 | should not as a held input: the pace as lived differs five to twelve times and `time` states one pace | not recorded; head `time` digest `a18887c8ac` in all |
| last session, first turn to last task, ms | 688 | 946 | 6951 | 2835 | the same | not recorded |
| between two sessions, ms (stated `session_gap_ms` 0) | 4318 | 4368 | 5265 | 4795 | equal within a quarter | not recorded |
| commit date of the project | 2026-03-04T05:06:07Z | the same | the same | the same | equal | head `time` |
| deadlines (task 30,000 ms; history 120,000 ms) | the same | | | | equal; the task's is the one budget that the driver enforces | head `time`, `budget` |
| zone (`TZ`) of the harness and its shell | unset | unset | unset | unset | equal; the operator's | not recorded |
| clock of the daemon | none | none | the host's | the host's | by design | not recorded; a plant an hour off told nothing |
| **The budget and what is charged** | | | | | | |
| stated `task_budgets`, `context_window_tokens` | the same | | | | equal by construction | head `budget` |
| harness model calls a task | 1 | 2 | 1 | 1 | by design | rows; held against `max_model_calls` by nothing (`OUTSIDE-explore-budget-stated-not-charged.md`; prototype `8f074a2fa`) |
| tool calls a task | 0 | 1 | 0 | 0 | by design | rows; held against nothing |
| `tokens_in` of the first task | 14,088 | 29,106 | 22,714 | 22,223 | by design | rows; held against `max_tokens_in` by nothing |
| product calls a task | 0 | 0 | 1 | 0 | by design | rows |
| window given to the harness (`limit.context` of the arm's `opencode.json`) and to the gateway | 180,000 | 180,000 | 180,000 | 180,000 | equal | the head states the run's window, not the arm's |
| output limit given (`limit.output`) | 4096 | 4096 | 4096 | 4096 | equal | the same |
| `elapsed_ms` of a task, median | 53 | 109 | 92 | 84 | by design; spread of `none` over ten runs 52 to 58 | rows; the wait behind a turn is left out, as the document says |
| **The model and the harness's settings** | | | | | | |
| `model`, `small_model` of the arm's `opencode.json` | the stated one, twice | the same | the same | the same | equal | head `model` |
| compaction of the harness (`compaction` in `opencode.json`) | `auto: true, prune: true` | the same | `auto: false, prune: false` | `auto: false, prune: false` | by design for `eidnara`; for `eidnara_off` it is a second thing that differs from `none` beside memory (Eidnara's history editing is on, with `execute_threshold_percentage` 65) | nowhere |
| plugins of the harness | none | none (an MCP server for the log) | `packages/opencode-plugin/dist/index.js` of the checkout | the same | by design | the manifest's `build` is the fixture's digest alone; the plugin's bundle is in no digest (`OUTSIDE-explore-plugin-in-no-digest.md`; prototype `1137610e5`) |
| an `eidnara.jsonc` in the arm's home | present (`execute_threshold_percentage` 40, `auto_capture` false), read by nothing | the same | the arm's | the arm's, `memory.enabled` false | equal in effect | nowhere |

Pi 1.10.0, lived twice: at the tip under the trace (`rpi`) and behind the seat's first two prototypes (`qpi`). At the tip its system text holds `<cwd>…/arms/0-fresh-none/work</cwd>` once and no date, so the same should-not stands there: four arms send four texts and, without the path, `none` and `keyed` send one and `eidnara` and `eidnara_off` one; `tokens_in` of `none` reads 19812 fresh and 19809 aged, of `eidnara_off` 50567 and 50565. What Pi does not share with OpenCode: its `PATH` is one for the four means (Node stands on it in each), it made no connection beside the loopback in the trace, it wrote nothing outside an arm's directories, and its shell tool names no scratch directory. The pace as lived differs more: the arms lasted 1.6, 1.6, 18.0 and 10.2 s and the median from turn to turn was 7, 11, 826 and 293 ms (`qpi`; 14, 25, 658 and 349 ms under the trace).

Limits: one run a cell behind most lines (the figures in bytes and tokens were the same in every run that I made with the same `--out` length: `r1`, `r3`, `r4`); the times are of this host, with other runs of mine beside them from 05:19 on.
