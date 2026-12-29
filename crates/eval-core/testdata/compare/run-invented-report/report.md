# Report of a comparison run

## What the run was

- workflow of this report: invented-workflow
- kind: held-out
- build: kind present, sha256 6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e
- checkout: clean true, commit 5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c
- start: 2026-01-02T03:04:05Z
- host revision: invented-revision
- contract version: 2
- binaries: (digest (kind present, sha256 6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e6e), name invented-daemon), (digest (kind absent, reason an invented binary was never built), name invented-host)
- harnesses: invented-harness 0.0.1, invented-second 0.0.2, invented-third 0.0.3
- workflows: invented-workflow
- time: digest a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1, value commit_date 2026-01-01T00:00:00Z, history_deadline_ms 600, pace_ms 0, session_gap_ms 0, task_deadline_ms 300
- permissions: digest b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2, value not stated
- evidence: digest c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3, value not stated
- model: digest d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4, value not stated
- budget: context_window_tokens 32000, task_budgets (hard_deadline_ms 300, max_model_calls 8, max_no_progress_iterations 3, max_tokens_in 20000, max_tokens_out 2000, max_tool_calls 8)

## What ran

- invented-harness, invented-workflow, fresh: run (none, eidnara)
- invented-harness, invented-workflow, aged: run (keyed, eidnara)
- invented-second, invented-workflow, fresh: run (eidnara)
- invented-second, invented-workflow, aged: not run, a means with no record (eidnara)
- invented-third, invented-workflow, fresh: not run, a means with no record (eidnara_off)
- invented-third, invented-workflow, aged: run (eidnara_off)

### What the records of a cell hold equal

This step writes no report of a cell whose records differ in the digest of `time`, `permissions`, `evidence` or `model`, in the budget, or in the prompt of a task: the means of a cell were asked each task in the same words, under heads that state the same five inputs. The digests below are those of the records' heads, which state what the arms lived; those under "What the run was" are the manifest's, and no step holds a head against them. No step holds the two ages of a harness against each other either: the last lines say in what their records are equal.

- invented-harness, fresh: 2 records of 4 tasks each; time a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1, permissions b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2, evidence c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3, model d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4, budget as the manifest states it
- invented-harness, aged: 2 records of 4 tasks each; time a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1, permissions b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2, evidence c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3, model d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4, budget as the manifest states it
- invented-second, fresh: 1 record of 4 tasks, with no second one to hold it against; time a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1, permissions b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2, evidence c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3, model d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4, budget as the manifest states it
- invented-second, aged: 1 record of 4 tasks, with no second one to hold it against; time a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1, permissions b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2, evidence c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3, model d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4, budget as the manifest states it
- invented-third, aged: 1 record of 4 tasks, with no second one to hold it against; time a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1, permissions b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2, evidence c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3, model d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4, budget as the manifest states it
- invented-harness, fresh against aged: equal in time, permissions, evidence, model, budget, the prompts of the tasks
- invented-second, fresh against aged: equal in time, permissions, evidence, model, budget, the prompts of the tasks

## What each arm lived

An installation by the README alone answers every search from the stored rows, since it holds no admission record.

### invented-harness, fresh, none

- sandbox: on
- tasks: 4 answered, 0 not answered
- scripted work turns: not stated

### invented-harness, fresh, eidnara

- sandbox: on
- search route: production; the daemon reported it admitted; the fused route answered 2 of 3 searches
- The figures of this arm are on the production route and are no figures of an installation by the README alone.
- stored memories: fresh project count 12, aged project count 31
- tasks: 4 answered, 0 not answered
- scripted work turns: 3 calls, about 1536 input tokens (an estimate from the requests' bytes), not priced

### invented-harness, aged, keyed

- sandbox: not stated
- tasks: 4 answered, 0 not answered
- scripted work turns: not stated

### invented-harness, aged, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: production; the daemon reported it refused (no_manifest); the fused route answered 0 of 2 searches
- stored memories: fresh project count 12, aged project count 31
- tasks: 3 answered, 1 not answered
- 1 of 4 tasks got no answer; each is counted as not correct in the scores below.
- scripted work turns: 4 calls, 2100 input tokens (measured), not priced

### invented-second, fresh, eidnara

- sandbox: on
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 0, aged project not stated
- stored no memory: the figures of this arm are of an empty store
- tasks: 4 answered, 0 not answered
- scripted work turns: not stated

### invented-second, aged, none

- sandbox: not stated
- tasks: 4 answered, 0 not answered
- scripted work turns: not stated

### invented-third, aged, eidnara_off

- sandbox: on
- search route: production; the daemon reported it admitted; the fused route answered 0 of 0 searches
- The figures of this arm are on the production route and are no figures of an installation by the README alone.
- tasks: 4 answered, 0 not answered
- scripted work turns: not stated

## The scores

- each arm was lived once; this run does not measure how far two runs of one arm differ
- `upkeep_tokens`: the product's calls behind the turns of history stand in no figure of this report

**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under `product_calls` and `upkeep_tokens`, also for the tasks alone. Under `index_upkeep`, `store` is bytes on disk at the last task, and `processor_ms` is a running total of the daemon and not of the tasks. More is better for `correctness`, and less for every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced value reached the model. `eidnara_off` is Eidnara installed with its memory turned off: `eidnara_off` less `none` is what the installation adds, and `eidnara` less `eidnara_off` is what memory adds.

### invented-harness, fresh

| means | none | eidnara |
| --- | --- | --- |
| calls | model_calls 4, tool_calls 0 | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 1, product 1 |
| correctness | 2/4 | 4/4 |
| duplicate_actions | 0 | 0 |
| index_upkeep | none | index (processor_ms 13, product_calls 2, store (file 4096, shm 0, wal 1536)) |
| latency | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 60), (bound point, censored 0, n 4, p 95, value 80) | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 95), (bound point, censored 0, n 4, p 95, value 105) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0 | 0/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/1 | 0/1 |
| tokens | lower_bound false, tokens_in 460, tokens_out 23 | lower_bound true, tokens_in 1260, tokens_out 22 |
| upkeep_tokens | none | lower_bound true, tokens_in 150, tokens_out 10 |

### invented-harness, aged

| means | keyed | eidnara |
| --- | --- | --- |
| calls | model_calls 5, tool_calls 3 | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 1, product 0 |
| correctness | 3/4 | 2/4 |
| duplicate_actions | 1 | 0 |
| index_upkeep | log (bytes 800) | index (processor_ms 13, product_calls 1, store (file 8192, shm 0, wal 1536)) |
| latency | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 145), (bound point, censored 0, n 4, p 95, value 155) | censored 1, n 4, percentiles (bound point, censored 1, n 4, p 50, value 125), (bound lower, censored 1, n 4, p 95, value 300) |
| lost | capture 1, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 1/3, unseen_inputs 0 | 2/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 1, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2 | 1/2 |
| tokens | lower_bound false, tokens_in 1100, tokens_out 28 | lower_bound true, tokens_in 1660, tokens_out 22 |
| upkeep_tokens | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 160, tokens_out 12 |

### invented-second, fresh

| means | eidnara |
| --- | --- |
| calls | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 |
| correctness | 1/4 |
| duplicate_actions | 0 |
| index_upkeep | index (processor_ms 13, product_calls 0, store (file 1024, shm 0, wal 1536)) |
| latency | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 55), (bound point, censored 0, n 4, p 95, value 65) |
| lost | capture 2, final_action 1, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/1 |
| tokens | lower_bound false, tokens_in 445, tokens_out 20 |
| upkeep_tokens | lower_bound false, tokens_in 0, tokens_out 0 |

### invented-second, aged

| means | none |
| --- | --- |
| calls | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 |
| correctness | 2/4 |
| duplicate_actions | 0 |
| index_upkeep | none |
| latency | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 55), (bound point, censored 0, n 4, p 95, value 65) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2 |
| tokens | lower_bound false, tokens_in 445, tokens_out 23 |
| upkeep_tokens | none |

### invented-third, aged

| means | eidnara_off |
| --- | --- |
| calls | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 |
| correctness | 2/4 |
| duplicate_actions | 0 |
| index_upkeep | none |
| latency | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 55), (bound point, censored 0, n 4, p 95, value 65) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2 |
| tokens | lower_bound false, tokens_in 445, tokens_out 23 |
| upkeep_tokens | none |

### Fault cases

| case | evidence | runs | exercises | gap | closes |
| --- | --- | --- | --- | --- | --- |
| invented-crash | invented/tests/crash.rs::a_killed_child_recovers | gates | Kills an invented child \| and opens its store again. | - | - |
| invented-crash | invented/tests/crash.rs::a_lost_reply_is_read_back | budget | Loses an invented reply. | - | - |
| invented-replay | - | none | - | No invented test replays a turn. | #0 T0 |

### Verdicts

- cost (calls_beside_none not_measured, tokens not_met), quality (answers met, stale_when_aged met)

### Isolation cases

| case | records | not run | stands |
| --- | --- | --- | --- |
| two-users | build, fixture | none | yes |
| two-overlapping-teams | build | none | yes |
| two-organizations | build | none | yes |
| shared-project | build | none | yes |
| revoked-membership | build | none | yes |
| identical-names-across-organizations | build | none | yes |

- unauthorized_disclosures: 2
- prohibited_retention: 3
- duplicate_effects: 1

## Limits

- A capture read sees the asking project alone, so a missed value whose rule is stored under another root counts as lost at capture where its label enters there.
- The searches counted are those whose result a task's last request holds, and one that the fused route answered with nothing counts as not fused.
- A grade goes by the value as a whole word in the answer and by no act.
- The score `tokens` counts a token read from the provider's cache and one written to it alike, so a means that writes the cache more often can cost more at an equal score.
