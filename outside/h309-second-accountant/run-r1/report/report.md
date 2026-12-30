# Report of a comparison run

## What the run was

- workflow of this report: h309-invented-depot
- kind: not stated
- build: kind present, sha256 8f8ab26b9e74b21002a841d5d719609cd8d77efbed5fc42eba81687dd08e9925
- checkout: not stated
- start: not stated
- host revision: not stated
- contract version: not stated
- binaries: not stated
- harnesses: h309-invented-harness 0.0.0
- workflows: h309-invented-depot
- time: digest aaad4fa37943b71e9dcf9eada7f3798ebcd138eb7b091194e2be944928cea8d5, value commit_date (aged 2026-02-03T04:05:06Z, fresh 2026-02-03T04:05:06Z), history_deadline_ms 120000, pace_ms 0, session_gap_ms 0, task_deadline_ms 20000
- permissions: digest 8a6d20ac3ad48cf4a04bbb7c21ee24bb6cd1b79b8beb60e304a908d6da8f1e4c, value principal the user that runs the driver, sandbox off, tools (h309-invented-harness (eidnara (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), eidnara_off (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), keyed (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (keyed_lookup), (keyed_search), none (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write))), workspace a directory of the arm's own, which holds the project's files
- evidence: digest ba420aa2d3fc43448c96f97a740e288a2f1957a52f4251448afb20ed44fc2b00, value project (aged b95e4027af1d6811bca500ca4d1d2ff6482fa4ab669b8f3d0390c2af31a1360e, fresh e23d03a3961aceb66b687c453c27e79a36a0f43cfa62c2941dd92e54457689ec), workflow f62a1a515793f89da25322bf9d2b407aef604ea206f82a6bd9f16f2bace813c4
- model: digest ccfd02f0353a5142ca9346f9711e7c2135bbca177ca6fbd125ee8ab3c4d8f79e, value harness (identifier invented.scripted-model-v1, output_tokens 4096), product (identifier invented.scripted-model-v1)
- budget: context_window_tokens 180000, task_budgets (hard_deadline_ms 20000, max_model_calls 8, max_no_progress_iterations 3, max_tokens_in 200000, max_tokens_out 8192, max_tool_calls 8)

## What ran

- h309-invented-harness, h309-invented-depot, fresh: run (none, keyed, eidnara, eidnara_off)
- h309-invented-harness, h309-invented-depot, aged: run (none, keyed, eidnara, eidnara_off)

## What each arm lived

An installation by the README alone answers every search from the stored rows, since it holds no admission record.

### h309-invented-harness, fresh, none

- ran without the sandbox: its arms could read each other's files
- tasks: 8 answered, 0 not answered
- scripted work turns: 11 calls, about 152933 input tokens (an estimate from the requests' bytes), not priced

### h309-invented-harness, fresh, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 7 answered, 1 not answered
- 1 of 8 tasks got no answer; each is counted as not correct in the scores below.
- scripted work turns: 11 calls, about 157222 input tokens (an estimate from the requests' bytes), not priced

### h309-invented-harness, fresh, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 1 searches
- stored memories: fresh project count 8, aged project count 10
- tasks: 8 answered, 0 not answered
- scripted work turns: 11 calls, about 242357 input tokens (an estimate from the requests' bytes), not priced

### h309-invented-harness, fresh, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 8 answered, 0 not answered
- scripted work turns: 11 calls, about 241889 input tokens (an estimate from the requests' bytes), not priced

### h309-invented-harness, aged, none

- ran without the sandbox: its arms could read each other's files
- tasks: 8 answered, 0 not answered
- scripted work turns: 18 calls, about 248180 input tokens (an estimate from the requests' bytes), not priced

### h309-invented-harness, aged, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 7 answered, 1 not answered
- 1 of 8 tasks got no answer; each is counted as not correct in the scores below.
- scripted work turns: 18 calls, about 255196 input tokens (an estimate from the requests' bytes), not priced

### h309-invented-harness, aged, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 1 searches
- stored memories: fresh project count 8, aged project count 10
- tasks: 8 answered, 0 not answered
- scripted work turns: 18 calls, about 398471 input tokens (an estimate from the requests' bytes), not priced

### h309-invented-harness, aged, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 8 answered, 0 not answered
- scripted work turns: 18 calls, about 393637 input tokens (an estimate from the requests' bytes), not priced

## The scores

- each arm was lived once; this run does not measure how far two runs of one arm differ
- `upkeep_tokens`: the product's calls behind the turns of history stand in no figure of this report

**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under `product_calls` and `upkeep_tokens`, also for the tasks alone. Under `index_upkeep`, `store` is bytes on disk at the last task, and `processor_ms` is a running total of the daemon and not of the tasks. More is better for `correctness`, and less for every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced value reached the model. `eidnara_off` is Eidnara installed with its memory turned off: `eidnara_off` less `none` is what the installation adds, and `eidnara` less `eidnara_off` is what memory adds.

### h309-invented-harness, fresh

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 8, tool_calls 0 | model_calls 17, tool_calls 9 | model_calls 9, tool_calls 1 | model_calls 8, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 1, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 3/8 | 4/8 | 5/8 | 2/8 |
| duplicate_actions | 0 | 1 | 0 | 0 |
| index_upkeep | none | log (bytes 3793) | index (processor_ms 2670, product_calls 8, store (file 1843200, shm 65536, wal 7140024)) | index (processor_ms 1860, product_calls 0, store (file 1794048, shm 65536, wal 4346664)) |
| latency | censored 0, n 8, percentiles (bound point, censored 0, n 8, p 50, value 54), (bound point, censored 0, n 8, p 95, value 68) | censored 1, n 8, percentiles (bound point, censored 1, n 8, p 50, value 106), (bound lower, censored 1, n 8, p 95, value 20000) | censored 0, n 8, percentiles (bound point, censored 0, n 8, p 50, value 90), (bound point, censored 0, n 8, p 95, value 186) | censored 0, n 8, percentiles (bound point, censored 0, n 8, p 50, value 83), (bound point, censored 0, n 8, p 95, value 106) |
| lost | capture 5, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 1, model_input 0, retrieval 1, selection 1 | capture 1, final_action 1, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 5, final_action 1, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 5/6, unseen_inputs 0 | 2/6, unseen_inputs 0 | 1/6, unseen_inputs 0 | 5/6, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2 | 1/2 | 1/2 | 0/2 |
| tokens | lower_bound false, tokens_in 111270, tokens_out 663 | lower_bound true, tokens_in 240641, tokens_out 1944 | lower_bound false, tokens_in 203574, tokens_out 817 | lower_bound false, tokens_in 175959, tokens_out 664 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 45036, tokens_out 1048 | lower_bound false, tokens_in 0, tokens_out 0 |

### h309-invented-harness, aged

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 8, tool_calls 0 | model_calls 17, tool_calls 9 | model_calls 9, tool_calls 1 | model_calls 8, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 1, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 3/8 | 4/8 | 4/8 | 2/8 |
| duplicate_actions | 0 | 1 | 0 | 0 |
| index_upkeep | none | log (bytes 5112) | index (processor_ms 3140, product_calls 8, store (file 1937408, shm 65536, wal 8149424)) | index (processor_ms 2000, product_calls 0, store (file 1798144, shm 65536, wal 4326064)) |
| latency | censored 0, n 8, percentiles (bound point, censored 0, n 8, p 50, value 55), (bound point, censored 0, n 8, p 95, value 81) | censored 1, n 8, percentiles (bound point, censored 1, n 8, p 50, value 106), (bound lower, censored 1, n 8, p 95, value 20000) | censored 0, n 8, percentiles (bound point, censored 0, n 8, p 50, value 100), (bound point, censored 0, n 8, p 95, value 191) | censored 0, n 8, percentiles (bound point, censored 0, n 8, p 50, value 83), (bound point, censored 0, n 8, p 95, value 115) |
| lost | capture 5, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 1, model_input 0, retrieval 1, selection 1 | capture 2, final_action 1, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 5, final_action 1, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 5/6, unseen_inputs 0 | 2/6, unseen_inputs 0 | 2/6, unseen_inputs 0 | 5/6, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 1, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/4 | 1/4 | 2/4 | 0/4 |
| tokens | lower_bound false, tokens_in 111263, tokens_out 663 | lower_bound true, tokens_in 241738, tokens_out 1944 | lower_bound false, tokens_in 204420, tokens_out 817 | lower_bound false, tokens_in 175954, tokens_out 664 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 46260, tokens_out 1048 | lower_bound false, tokens_in 0, tokens_out 0 |

### Fault cases

- not stated

### Verdicts

- cost (c_calls_keyed_over_none_fresh not_met, c_latency_keyed_fresh met, c_latency_none_fresh met, c_tokens_eidnara_over_none_fresh met, c_tokens_keyed_aged not_measured, c_tokens_keyed_aged_floor met, c_upkeep_eidnara_aged met, c_upkeep_keyed_fresh met, c_upkeep_none_fresh not_measured, c_upkeep_tokens_eidnara_fresh met, c_upkeep_tokens_keyed_aged met, c_upkeep_tokens_none_aged not_measured), quality (q_correct_eidnara_fresh met, q_correct_eidnara_over_none_aged met, q_duplicates_keyed_aged not_met, q_missed_keyed_fresh met, q_stale_eidnara_aged not_met, q_stale_none_fresh met)

### Isolation cases

- not stated

## Limits

- A capture read sees the asking project alone, so a missed value whose rule is stored under another root counts as lost at capture where its label enters there.
- The searches counted are those whose result a task's last request holds, and one that the fused route answered with nothing counts as not fused.
- A grade goes by the value as a whole word in the answer and by no act.
- The score `tokens` counts a token read from the provider's cache and one written to it alike, so a means that writes the cache more often can cost more at an equal score.
