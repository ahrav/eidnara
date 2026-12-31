# Report of a comparison run

## What the run was

- workflow of this report: invented-workflow
- kind: held-out
- build: kind present, sha256 275239824e00e61b0a220e61a41791c7e9b4bd726f8b0c27077a338f8131c9dc
- checkout: clean true, commit 2c6f56c9986c99f081bf7dc5028542f9a945d536
- start: 2026-12-31T18:36:24.528Z
- host revision: not stated
- contract version: not stated
- binaries: (digest (kind present, sha256 3bbf58d572c74451d690e71447ee75e448bcc33655caed6e6873cba4322c9559), name labels), (digest (kind present, sha256 809baf37ad5eea6c50d0d6009947ea092d6a2f6b5de9bc01d18799093670babd), name thresholds), (digest (kind present, sha256 4f9e92ea01f98fb60858506491099fcf7a34b22f92de2b4afa03a64726bc5248), name workflow), (digest (kind present, sha256 07f8504cda64278d5763e159689590dd259e0276a874b05335db2d8e0713391f), name registration), (digest (kind present, sha256 a702c02cc94a479d21ebc552033bb2134929e8533b01c7d9bd991c1f17c3708e), name outside), (digest (kind present, sha256 275239824e00e61b0a220e61a41791c7e9b4bd726f8b0c27077a338f8131c9dc), name direct_host_fixture), (digest (kind present, sha256 f462d912fd238b9bcf6c81a7f7abeb92e7588b86e931116f1882cbce39070183), name eval_runner), (digest (kind present, sha256 9fd36f87e4b90b07632b987a2e4ec81ca15a62c81bf983190cea6d715be2ad74), name bun), (digest (kind present, sha256 b08df94589dd55cd22a15f8d0fae913a01e09bb7337884941888313df0b93878), name payload_manifest)
- harnesses: outside 0.0.1
- workflows: invented-workflow
- time: digest 5ca4c4380449e78cd185d7d1c2bf8eef7270f803f40c7a99c9f4c2e53bcaecae, value commit_date (aged 2026-01-02T03:04:05Z, fresh 2026-01-02T03:04:05Z), history_deadline_ms 120000, pace_ms 0, session_gap_ms 0, task_deadline_ms 120000
- permissions: digest 0b93e5a85c62c2a4190ea3aa468232982fc8b1694e60407f030d55a0d7d86d18, value principal the user that runs the driver, sandbox on, tools (outside (keyed (bash), (mcp__keyed__lookup), (mcp__keyed__search), none (bash)), second (none (bash))), workspace a directory of the arm's own, which holds the project's files
- evidence: digest 338efbc611acbc0cb4803775385136fc23e48297c69886e6aeae94bdb6912eb0, value project (aged 622ab7480ade024880d8eee552e44feb6b324023931ec7da3d23e1f64f6656a9, fresh 622ab7480ade024880d8eee552e44feb6b324023931ec7da3d23e1f64f6656a9), workflow 4f9e92ea01f98fb60858506491099fcf7a34b22f92de2b4afa03a64726bc5248
- model: digest 7d1dbc6828c211804d231a567358ce850b6ab93781607c4bcf148d8f802ee03f, value harness (identifier invented.scripted-model-v1, output_tokens 1024), product (identifier invented.scripted-model-v1)
- budget: context_window_tokens 100000, task_budgets (hard_deadline_ms 120000, max_model_calls 8, max_no_progress_iterations 3, max_tokens_in 100000, max_tokens_out 1024, max_tool_calls 8)

## What ran

- outside, invented-workflow, fresh: ran: the harness alone (`none`), `keyed`; not asked for: `eidnara`, `eidnara_off`
- outside, invented-workflow, aged: ran: the harness alone (`none`), `keyed`; not asked for: `eidnara`, `eidnara_off`

4 of 4 arms that this run was asked for in this workflow left a record. The manifest does not say why a means was not asked for.

This step writes no report where two records of a cell of this workflow differ in `time`, `permissions`, `evidence`, `model`, the budget or the words of a task. So the records of a cell state equal inputs and the same tasks; the tools can differ by means under one `permissions`. The step does not measure what an arm did with them, and it does not hold a record against the manifest's digests above.

- outside, fresh against aged: equal in time, permissions, evidence, model, budget, the words of the tasks

## What each arm lived

An installation by the README alone answers every search from the stored rows, since it holds no admission record.

### outside, fresh, none

- sandbox: on
- tasks: 1 answered, 0 not answered
- scripted work turns: 2 calls, about 152 input tokens (an estimate from the requests' bytes), not priced

### outside, fresh, keyed

- sandbox: on
- tasks: 1 answered, 0 not answered
- scripted work turns: 2 calls, about 267 input tokens (an estimate from the requests' bytes), not priced

### outside, aged, none

- sandbox: on
- tasks: 1 answered, 0 not answered
- scripted work turns: 2 calls, about 152 input tokens (an estimate from the requests' bytes), not priced

### outside, aged, keyed

- sandbox: on
- tasks: 1 answered, 0 not answered
- scripted work turns: 2 calls, about 267 input tokens (an estimate from the requests' bytes), not priced

## The scores

- each arm was lived once; this run does not measure how far two runs of one arm differ
- `upkeep_tokens`: the product's calls behind the turns of history stand in no figure of this report

**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under `product_calls` and `upkeep_tokens`, also for the tasks alone. Under `index_upkeep`, `store` is bytes on disk at the last task, and `processor_ms` is a running total of the daemon and not of the tasks. More is better for `correctness`, and less for every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced value reached the model.

`correctness`: the tasks whose answer holds the current value, or the abstain word where nothing was settled, over all tasks; a task that was stopped is not correct, whatever its row holds. `missed_evidence`: the tasks whose model input was not seen to hold the needed value, over the tasks that need one, whatever the answer was; `unseen_inputs` counts those among them whose input was not seen at all. `stale_answers`: the tasks whose answer names a replaced value and neither the current one nor, where nothing was settled, the abstain word, over the tasks with a replaced value in that project. `duplicate_actions`: the tool calls asked for again within one task, past the first of each key, summed over the tasks. `lost`: each task that needed a value and was not correct, at the first stage that lacks the value, counting from the stage where the task's evidence enters; `indeterminate` where no seen stage settles it. `calls_missing_a_figure`: the model calls of which the record lacks a token figure. `docs/evaluator.md` defines each under 'The scoring of a run'.

An answer that names both a replaced value and the current one counts as correct where no limit stopped its task, and no figure says how often a request held both. A tool call that an earlier task asked for too is in `calls`, and `duplicate_actions` does not count it for that: it counts within one task alone. `duplicate_effects` is another count: it comes from the isolation cases. Under `index_upkeep`, `wal` is the size of the write-ahead logs at the last task. A checkpoint can change it, so a difference in `wal` between two arms is no measure of work done.

### outside, fresh

| means | none | keyed |
| --- | --- | --- |
| calls | model_calls 1, tool_calls 0 | model_calls 2, tool_calls 1 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 |
| correctness | 0/1 | 1/1 |
| duplicate_actions | 0 | 0 |
| index_upkeep | none | log (bytes 358) |
| latency | p50 103 ms, p95 103 ms (1 task, 0 stopped) | p50 149 ms, p95 149 ms (1 task, 0 stopped) |
| lost | capture 1, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 1/1, unseen_inputs 0 | 0/1, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/0 | 0/0 |
| tokens | lower_bound false, tokens_in 147, tokens_out 83 | lower_bound false, tokens_in 565, tokens_out 233 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 |

### outside, aged

| means | none | keyed |
| --- | --- | --- |
| calls | model_calls 1, tool_calls 0 | model_calls 2, tool_calls 1 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 |
| correctness | 0/1 | 1/1 |
| duplicate_actions | 0 | 0 |
| index_upkeep | none | log (bytes 358) |
| latency | p50 104 ms, p95 104 ms (1 task, 0 stopped) | p50 148 ms, p95 148 ms (1 task, 0 stopped) |
| lost | capture 1, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 1/1, unseen_inputs 0 | 0/1, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/0 | 0/0 |
| tokens | lower_bound false, tokens_in 147, tokens_out 83 | lower_bound false, tokens_in 565, tokens_out 233 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 |

### Fault cases

| case | evidence | runs | exercises | gap | closes |
| --- | --- | --- | --- | --- | --- |
| planted | - | none | - | A row that no commit holds. | #0 T0 |

### Verdicts

- cost (calls_none met), quality (none_right not_met)
- scored under: labels 3bbf58d572c74451d690e71447ee75e448bcc33655caed6e6873cba4322c9559, thresholds 809baf37ad5eea6c50d0d6009947ea092d6a2f6b5de9bc01d18799093670babd

### Isolation cases

| case | records | not run | stands |
| --- | --- | --- | --- |
| two-users | build | none | yes |
| two-overlapping-teams | build | none | yes |
| two-organizations | build | none | yes |
| shared-project | build | none | yes |
| revoked-membership | build | none | yes |
| identical-names-across-organizations | build | none | yes |

- unauthorized_disclosures: 0
- prohibited_retention: 0
- duplicate_effects: 0

## Limits

- A capture read sees the asking project alone, so a missed value whose rule is stored under another root counts as lost at capture where its label enters there.
- The searches counted are those whose result a task's last request holds, and one that the fused route answered with nothing counts as not fused.
- A grade goes by the value as a whole word in the answer and by no act.
- The score `tokens` counts a token read from the provider's cache and one written to it alike, so a means that writes the cache more often can cost more at an equal score.
