# Report of a comparison run

## What the run was

- workflow of this report: h318-invented-station
- kind: not stated
- build: kind present, sha256 e1a067064c46a867bf314c8de3decabe3678df8e6fbcc71081dcd6f65557a0cd
- checkout: not stated
- start: not stated
- host revision: not stated
- contract version: not stated
- binaries: (digest (kind present, sha256 cb739a6f2aed3d0d29a17377e5f473e2af63506e387faf5659a7da9e9b114d53), name opencode-plugin)
- harnesses: h318-invented-opencode 0.0.0
- workflows: h318-invented-station
- time: digest 59ccde3736afcd6620630c43d17a924814822620e8de9966dadce02876123e86, value commit_date (aged 2026-03-04T05:06:07Z, fresh 2026-03-04T05:06:07Z), history_deadline_ms 120000, pace_ms 0, session_gap_ms 0, task_deadline_ms 30000
- permissions: digest 03943bcdc4806b6dbf3fd859d74a823d006da1dd482947fb8c7b1abd719c50b3, value principal the user that runs the driver, sandbox off, tools (h318-invented-opencode (eidnara (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), eidnara_off (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), keyed (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (keyed_lookup), (keyed_search), none (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write)), h318-invented-pi (eidnara (bash), (edit), (read), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), (todowrite), eidnara_off (bash), (edit), (read), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), (todowrite), keyed (bash), (edit), (read), (write), (mcp__keyed__lookup), (mcp__keyed__search), none (bash), (edit), (read), (write))), workspace a directory of the arm's own, which holds the project's files
- evidence: digest d55874c4f3f1a73f2972eacd721b888a03b9be5c457fde47fbaf3c774e61659f, value project (aged daf398132902478f869f383ff00f7e1b51c5843c64fcd07947eb6b546530fbf9, fresh d1f54dafc9807ae7f2f3cda057de9ef1c30376b6e427e78d99a08b5eb25c2d54), workflow 4997c26e31d2c392178b2e497468ef815b5337f6037687afdae37969ae317a97
- model: digest cc58b7d0cc205b332093bd6a9312958f97c1628bdc57cca9b6b1778eeeaab7ff, value harness (identifier invented.scripted-model-h318, output_tokens 4096), product (identifier invented.scripted-model-h318)
- budget: context_window_tokens 180000, task_budgets (hard_deadline_ms 30000, max_model_calls 8, max_no_progress_iterations 3, max_tokens_in 200000, max_tokens_out 8192, max_tool_calls 8)

## What ran

- h318-invented-opencode, h318-invented-station, fresh: run (none, keyed, eidnara, eidnara_off)
- h318-invented-opencode, h318-invented-station, aged: run (none, keyed, eidnara, eidnara_off)

## What each arm lived

An installation by the README alone answers every search from the stored rows, since it holds no admission record.

### h318-invented-opencode, fresh, none

- ran without the sandbox: its arms could read each other's files
- tasks: 6 answered, 0 not answered
- scripted work turns: 14 calls, about 197942 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-opencode, fresh, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 6 answered, 0 not answered
- scripted work turns: 14 calls, about 203382 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-opencode, fresh, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 8, aged project count 9
- tasks: 6 answered, 0 not answered
- scripted work turns: 14 calls, about 313307 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-opencode, fresh, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 6 answered, 0 not answered
- scripted work turns: 14 calls, about 311822 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-opencode, aged, none

- ran without the sandbox: its arms could read each other's files
- tasks: 6 answered, 0 not answered
- scripted work turns: 21 calls, about 293611 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-opencode, aged, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 6 answered, 0 not answered
- scripted work turns: 21 calls, about 301766 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-opencode, aged, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 8, aged project count 9
- tasks: 6 answered, 0 not answered
- scripted work turns: 21 calls, about 470458 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-opencode, aged, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 6 answered, 0 not answered
- scripted work turns: 21 calls, about 464333 input tokens (an estimate from the requests' bytes), not priced

## The scores

- each arm was lived once; this run does not measure how far two runs of one arm differ
- `upkeep_tokens`: the product's calls behind the turns of history stand in no figure of this report

**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under `product_calls` and `upkeep_tokens`, also for the tasks alone. Under `index_upkeep`, `store` is bytes on disk at the last task, and `processor_ms` is a running total of the daemon and not of the tasks. More is better for `correctness`, and less for every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced value reached the model. `eidnara_off` is Eidnara installed with its memory turned off: `eidnara_off` less `none` is what the installation adds, and `eidnara` less `eidnara_off` is what memory adds.

### h318-invented-opencode, fresh

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 6, tool_calls 0 | model_calls 12, tool_calls 6 | model_calls 6, tool_calls 0 | model_calls 6, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 3/6 | 5/6 | 5/6 | 3/6 |
| duplicate_actions | 0 | 0 | 0 | 0 |
| index_upkeep | none | log (bytes 4953) | index (processor_ms 4390, product_calls 6, store (file 1826816, shm 65536, wal 7028784)) | index (processor_ms 3290, product_calls 0, store (file 1785856, shm 65536, wal 4202464)) |
| latency | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 622), (bound point, censored 0, n 6, p 95, value 828) | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 1187), (bound point, censored 0, n 6, p 95, value 1241) | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 248), (bound point, censored 0, n 6, p 95, value 272) | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 251), (bound point, censored 0, n 6, p 95, value 283) |
| lost | capture 3, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 3, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 3/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 3/4, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2 | 1/2 | 1/2 | 0/2 |
| tokens | lower_bound false, tokens_in 86032, tokens_out 492 | lower_bound false, tokens_in 182776, tokens_out 1405 | lower_bound false, tokens_in 137879, tokens_out 501 | lower_bound false, tokens_in 134884, tokens_out 492 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 33709, tokens_out 786 | lower_bound false, tokens_in 0, tokens_out 0 |

### h318-invented-opencode, aged

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 6, tool_calls 0 | model_calls 12, tool_calls 6 | model_calls 6, tool_calls 0 | model_calls 6, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 3/6 | 5/6 | 5/6 | 3/6 |
| duplicate_actions | 0 | 0 | 0 | 0 |
| index_upkeep | none | log (bytes 6455) | index (processor_ms 4940, product_calls 6, store (file 1953792, shm 65536, wal 4977024)) | index (processor_ms 3150, product_calls 0, store (file 1785856, shm 65536, wal 4321944)) |
| latency | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 210), (bound point, censored 0, n 6, p 95, value 237) | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 435), (bound point, censored 0, n 6, p 95, value 454) | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 249), (bound point, censored 0, n 6, p 95, value 289) | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 241), (bound point, censored 0, n 6, p 95, value 268) |
| lost | capture 3, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 3, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 3/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 3/4, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/3 | 1/3 | 1/3 | 0/3 |
| tokens | lower_bound false, tokens_in 86032, tokens_out 492 | lower_bound false, tokens_in 183425, tokens_out 1405 | lower_bound false, tokens_in 138205, tokens_out 501 | lower_bound false, tokens_in 134884, tokens_out 492 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 34207, tokens_out 786 | lower_bound false, tokens_in 0, tokens_out 0 |

### Fault cases

- not stated

### Verdicts

- No bound was given: no figure here is held against one.

### Isolation cases

- not stated

## Limits

- A capture read sees the asking project alone, so a missed value whose rule is stored under another root counts as lost at capture where its label enters there.
- The searches counted are those whose result a task's last request holds, and one that the fused route answered with nothing counts as not fused.
- A grade goes by the value as a whole word in the answer and by no act.
- The score `tokens` counts a token read from the provider's cache and one written to it alike, so a means that writes the cache more often can cost more at an equal score.
