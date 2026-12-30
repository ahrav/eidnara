# Report of a comparison run

## What the run was

- workflow of this report: h318-invented-station
- kind: not stated
- build: kind present, sha256 e9aa9cda5eac8432103d44c3dc9c7c6f328bbfd4b21f74e7e8fbc137638f0935
- checkout: not stated
- start: not stated
- host revision: not stated
- contract version: not stated
- binaries: (digest (kind present, sha256 3578f72f22cd38ea0e960f01dbaee7ffd6f31596ccaa372e44767585c9365db1), name pi-plugin)
- harnesses: h318-invented-pi 0.0.0
- workflows: h318-invented-station
- time: digest 59ccde3736afcd6620630c43d17a924814822620e8de9966dadce02876123e86, value commit_date (aged 2026-03-04T05:06:07Z, fresh 2026-03-04T05:06:07Z), history_deadline_ms 120000, pace_ms 0, session_gap_ms 0, task_deadline_ms 30000
- permissions: digest 03943bcdc4806b6dbf3fd859d74a823d006da1dd482947fb8c7b1abd719c50b3, value principal the user that runs the driver, sandbox off, tools (h318-invented-opencode (eidnara (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), eidnara_off (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), keyed (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (keyed_lookup), (keyed_search), none (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write)), h318-invented-pi (eidnara (bash), (edit), (read), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), (todowrite), eidnara_off (bash), (edit), (read), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), (todowrite), keyed (bash), (edit), (read), (write), (mcp__keyed__lookup), (mcp__keyed__search), none (bash), (edit), (read), (write))), workspace a directory of the arm's own, which holds the project's files
- evidence: digest d55874c4f3f1a73f2972eacd721b888a03b9be5c457fde47fbaf3c774e61659f, value project (aged daf398132902478f869f383ff00f7e1b51c5843c64fcd07947eb6b546530fbf9, fresh d1f54dafc9807ae7f2f3cda057de9ef1c30376b6e427e78d99a08b5eb25c2d54), workflow 4997c26e31d2c392178b2e497468ef815b5337f6037687afdae37969ae317a97
- model: digest cc58b7d0cc205b332093bd6a9312958f97c1628bdc57cca9b6b1778eeeaab7ff, value harness (identifier invented.scripted-model-h318, output_tokens 4096), product (identifier invented.scripted-model-h318)
- budget: context_window_tokens 180000, task_budgets (hard_deadline_ms 30000, max_model_calls 8, max_no_progress_iterations 3, max_tokens_in 200000, max_tokens_out 8192, max_tool_calls 8)

## What ran

- h318-invented-pi, h318-invented-station, fresh: run (none, keyed, eidnara, eidnara_off)
- h318-invented-pi, h318-invented-station, aged: run (none, keyed, eidnara, eidnara_off)

## What each arm lived

An installation by the README alone answers every search from the stored rows, since it holds no admission record.

### h318-invented-pi, fresh, none

- ran without the sandbox: its arms could read each other's files
- tasks: 6 answered, 0 not answered
- scripted work turns: 14 calls, about 42799 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-pi, fresh, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 6 answered, 0 not answered
- scripted work turns: 14 calls, about 47967 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-pi, fresh, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 8, aged project count 9
- tasks: 6 answered, 0 not answered
- scripted work turns: 14 calls, about 117189 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-pi, fresh, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 6 answered, 0 not answered
- scripted work turns: 14 calls, about 114409 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-pi, aged, none

- ran without the sandbox: its arms could read each other's files
- tasks: 6 answered, 0 not answered
- scripted work turns: 21 calls, about 60672 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-pi, aged, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 6 answered, 0 not answered
- scripted work turns: 21 calls, about 68422 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-pi, aged, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 8, aged project count 9
- tasks: 6 answered, 0 not answered
- scripted work turns: 21 calls, about 181788 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-pi, aged, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 6 answered, 0 not answered
- scripted work turns: 21 calls, about 167993 input tokens (an estimate from the requests' bytes), not priced

## The scores

- each arm was lived once; this run does not measure how far two runs of one arm differ
- `upkeep_tokens`: the product's calls behind the turns of history stand in no figure of this report

**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under `product_calls` and `upkeep_tokens`, also for the tasks alone. Under `index_upkeep`, `store` is bytes on disk at the last task, and `processor_ms` is a running total of the daemon and not of the tasks. More is better for `correctness`, and less for every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced value reached the model. `eidnara_off` is Eidnara installed with its memory turned off: `eidnara_off` less `none` is what the installation adds, and `eidnara` less `eidnara_off` is what memory adds.

### h318-invented-pi, fresh

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 6, tool_calls 0 | model_calls 12, tool_calls 6 | model_calls 6, tool_calls 0 | model_calls 6, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 3/6 | 5/6 | 5/6 | 3/6 |
| duplicate_actions | 0 | 0 | 0 | 0 |
| index_upkeep | none | log (bytes 4753) | index (processor_ms 2670, product_calls 6, store (file 1851392, shm 65536, wal 7218304)) | index (processor_ms 1820, product_calls 0, store (file 1781760, shm 65536, wal 4247784)) |
| latency | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 5), (bound point, censored 0, n 6, p 95, value 86) | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 11), (bound point, censored 0, n 6, p 95, value 16) | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 51), (bound point, censored 0, n 6, p 95, value 55) | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 29), (bound point, censored 0, n 6, p 95, value 37) |
| lost | capture 3, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 3, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 3/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 3/4, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2 | 1/2 | 1/2 | 0/2 |
| tokens | lower_bound false, tokens_in 19807, tokens_out 492 | lower_bound false, tokens_in 50471, tokens_out 1420 | lower_bound false, tokens_in 56129, tokens_out 501 | lower_bound false, tokens_in 50547, tokens_out 492 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 32559, tokens_out 786 | lower_bound false, tokens_in 0, tokens_out 0 |

### h318-invented-pi, aged

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 6, tool_calls 0 | model_calls 12, tool_calls 6 | model_calls 6, tool_calls 0 | model_calls 6, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 3/6 | 5/6 | 5/6 | 3/6 |
| duplicate_actions | 0 | 0 | 0 | 0 |
| index_upkeep | none | log (bytes 5633) | index (processor_ms 3060, product_calls 6, store (file 2142208, shm 65536, wal 8318344)) | index (processor_ms 1930, product_calls 0, store (file 1785856, shm 65536, wal 4305464)) |
| latency | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 5), (bound point, censored 0, n 6, p 95, value 8) | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 11), (bound point, censored 0, n 6, p 95, value 15) | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 51), (bound point, censored 0, n 6, p 95, value 57) | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 30), (bound point, censored 0, n 6, p 95, value 33) |
| lost | capture 3, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 3, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 3/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 3/4, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/3 | 1/3 | 1/3 | 0/3 |
| tokens | lower_bound false, tokens_in 19807, tokens_out 492 | lower_bound false, tokens_in 51123, tokens_out 1420 | lower_bound false, tokens_in 56798, tokens_out 501 | lower_bound false, tokens_in 50547, tokens_out 492 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 33057, tokens_out 786 | lower_bound false, tokens_in 0, tokens_out 0 |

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
