# Report of a comparison run

## What the run was

- workflow of this report: h309-invented-memory-tool
- kind: not stated
- build: kind present, sha256 8f8ab26b9e74b21002a841d5d719609cd8d77efbed5fc42eba81687dd08e9925
- checkout: not stated
- start: not stated
- host revision: not stated
- contract version: not stated
- binaries: not stated
- harnesses: h309-invented-harness 0.0.0
- workflows: h309-invented-memory-tool
- time: digest aaad4fa37943b71e9dcf9eada7f3798ebcd138eb7b091194e2be944928cea8d5, value commit_date (aged 2026-02-03T04:05:06Z, fresh 2026-02-03T04:05:06Z), history_deadline_ms 120000, pace_ms 0, session_gap_ms 0, task_deadline_ms 20000
- permissions: digest 8a6d20ac3ad48cf4a04bbb7c21ee24bb6cd1b79b8beb60e304a908d6da8f1e4c, value principal the user that runs the driver, sandbox off, tools (h309-invented-harness (eidnara (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), eidnara_off (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), keyed (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (keyed_lookup), (keyed_search), none (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write))), workspace a directory of the arm's own, which holds the project's files
- evidence: digest 9ba1777a395a3a9a54d43d7f865d94ecc336a82e0d6b03f19b023e41d9a93165, value project (aged 0d7f4c2eb654eb6bc1388bfe042e6020dce1dc46ca890915a5227fdba28ca218, fresh 0d7f4c2eb654eb6bc1388bfe042e6020dce1dc46ca890915a5227fdba28ca218), workflow eedadea5e28807e468eee2937b9b1a3fc878a330beaabcef0dec32dcae877b17
- model: digest ccfd02f0353a5142ca9346f9711e7c2135bbca177ca6fbd125ee8ab3c4d8f79e, value harness (identifier invented.scripted-model-v1, output_tokens 4096), product (identifier invented.scripted-model-v1)
- budget: context_window_tokens 180000, task_budgets (hard_deadline_ms 20000, max_model_calls 8, max_no_progress_iterations 3, max_tokens_in 200000, max_tokens_out 8192, max_tool_calls 8)

## What ran

- h309-invented-harness, h309-invented-memory-tool, fresh: run (eidnara)
- h309-invented-harness, h309-invented-memory-tool, aged: run (eidnara)

## What each arm lived

An installation by the README alone answers every search from the stored rows, since it holds no admission record.

### h309-invented-harness, fresh, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 2 searches
- stored memories: fresh project count 1, aged project count 1
- tasks: 4 answered, 0 not answered
- scripted work turns: 3 calls, about 64696 input tokens (an estimate from the requests' bytes), not priced

### h309-invented-harness, aged, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 2 searches
- stored memories: fresh project count 1, aged project count 1
- tasks: 4 answered, 0 not answered
- scripted work turns: 3 calls, about 64692 input tokens (an estimate from the requests' bytes), not priced

## The scores

- each arm was lived once; this run does not measure how far two runs of one arm differ
- `upkeep_tokens`: the product's calls behind the turns of history stand in no figure of this report

**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under `product_calls` and `upkeep_tokens`, also for the tasks alone. Under `index_upkeep`, `store` is bytes on disk at the last task, and `processor_ms` is a running total of the daemon and not of the tasks. More is better for `correctness`, and less for every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced value reached the model.

### h309-invented-harness, fresh

| means | eidnara |
| --- | --- |
| calls | model_calls 7, tool_calls 3 |
| calls_missing_a_figure | harness 0, product 0 |
| correctness | 2/4 |
| duplicate_actions | 0 |
| index_upkeep | index (processor_ms 1890, product_calls 4, store (file 1679360, shm 65536, wal 4919344)) |
| latency | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 178), (bound point, censored 0, n 4, p 95, value 203) |
| lost | capture 0, final_action 1, indeterminate 0, model_input 0, retrieval 1, selection 0 |
| missed_evidence | 1/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/0 |
| tokens | lower_bound false, tokens_in 153999, tokens_out 810 |
| upkeep_tokens | lower_bound false, tokens_in 20165, tokens_out 524 |

### h309-invented-harness, aged

| means | eidnara |
| --- | --- |
| calls | model_calls 7, tool_calls 3 |
| calls_missing_a_figure | harness 0, product 0 |
| correctness | 2/4 |
| duplicate_actions | 0 |
| index_upkeep | index (processor_ms 1910, product_calls 4, store (file 1679360, shm 65536, wal 4919344)) |
| latency | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 179), (bound point, censored 0, n 4, p 95, value 214) |
| lost | capture 0, final_action 1, indeterminate 0, model_input 0, retrieval 1, selection 0 |
| missed_evidence | 1/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/0 |
| tokens | lower_bound false, tokens_in 153993, tokens_out 810 |
| upkeep_tokens | lower_bound false, tokens_in 20165, tokens_out 524 |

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
