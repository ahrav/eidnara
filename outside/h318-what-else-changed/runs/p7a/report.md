# Report of a comparison run

## What the run was

- workflow of this report: h318-invented-station
- kind: not stated
- build: kind present, sha256 e1a067064c46a867bf314c8de3decabe3678df8e6fbcc71081dcd6f65557a0cd
- checkout: not stated
- start: not stated
- host revision: not stated
- contract version: not stated
- binaries: not stated
- harnesses: h318-invented-opencode 0.0.0
- workflows: h318-invented-station
- time: digest 59ccde3736afcd6620630c43d17a924814822620e8de9966dadce02876123e86, value commit_date (aged 2026-03-04T05:06:07Z, fresh 2026-03-04T05:06:07Z), history_deadline_ms 120000, pace_ms 0, session_gap_ms 0, task_deadline_ms 30000
- permissions: digest 03943bcdc4806b6dbf3fd859d74a823d006da1dd482947fb8c7b1abd719c50b3, value principal the user that runs the driver, sandbox off, tools (h318-invented-opencode (eidnara (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), eidnara_off (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), keyed (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (keyed_lookup), (keyed_search), none (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write)), h318-invented-pi (eidnara (bash), (edit), (read), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), (todowrite), eidnara_off (bash), (edit), (read), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), (todowrite), keyed (bash), (edit), (read), (write), (mcp__keyed__lookup), (mcp__keyed__search), none (bash), (edit), (read), (write))), workspace a directory of the arm's own, which holds the project's files
- evidence: digest ecba4c3773ddf61ded5a317092edaaf2d08d007550cdbdba2573f52ed3c0b571, value project (aged 2886a3def37193cc29cdb8d1d59e91903e18e06175e03fc945a0291a912daee9, fresh 27ffe7b0e59062a63a83009dccc49b24885cd67f2d9dc63457ed17a86ad544a0), workflow f9d82b1939e6f236ace27fc69aa4586f6482b503bae8629d1f0db347b91e76c5
- model: digest cc58b7d0cc205b332093bd6a9312958f97c1628bdc57cca9b6b1778eeeaab7ff, value harness (identifier invented.scripted-model-h318, output_tokens 4096), product (identifier invented.scripted-model-h318)
- budget: context_window_tokens 180000, task_budgets (hard_deadline_ms 30000, max_model_calls 8, max_no_progress_iterations 3, max_tokens_in 200000, max_tokens_out 8192, max_tool_calls 8)

## What ran

- h318-invented-opencode, h318-invented-station, fresh: run (none)
- h318-invented-opencode, h318-invented-station, aged: run (none)

## What each arm lived

An installation by the README alone answers every search from the stored rows, since it holds no admission record.

### h318-invented-opencode, fresh, none

- ran without the sandbox: its arms could read each other's files
- tasks: 6 answered, 0 not answered
- scripted work turns: 18 calls, about 255295 input tokens (an estimate from the requests' bytes), not priced

### h318-invented-opencode, aged, none

- ran without the sandbox: its arms could read each other's files
- tasks: 6 answered, 0 not answered
- scripted work turns: 25 calls, about 351033 input tokens (an estimate from the requests' bytes), not priced

## The scores

- each arm was lived once; this run does not measure how far two runs of one arm differ
- `upkeep_tokens`: the product's calls behind the turns of history stand in no figure of this report

**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under `product_calls` and `upkeep_tokens`, also for the tasks alone. Under `index_upkeep`, `store` is bytes on disk at the last task, and `processor_ms` is a running total of the daemon and not of the tasks. More is better for `correctness`, and less for every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced value reached the model.

### h318-invented-opencode, fresh

| means | none |
| --- | --- |
| calls | model_calls 6, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 |
| correctness | 3/6 |
| duplicate_actions | 0 |
| index_upkeep | none |
| latency | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 53), (bound point, censored 0, n 6, p 95, value 71) |
| lost | capture 3, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 3/4, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2 |
| tokens | lower_bound false, tokens_in 87184, tokens_out 492 |
| upkeep_tokens | none |

### h318-invented-opencode, aged

| means | none |
| --- | --- |
| calls | model_calls 6, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 |
| correctness | 4/6 |
| duplicate_actions | 0 |
| index_upkeep | none |
| latency | censored 0, n 6, percentiles (bound point, censored 0, n 6, p 50, value 53), (bound point, censored 0, n 6, p 95, value 68) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/4, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/3 |
| tokens | lower_bound false, tokens_in 87312, tokens_out 497 |
| upkeep_tokens | none |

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
