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
- order of the means and of the tasks side by side: not stated
- time: digest a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1, value commit_date 2026-01-01T00:00:00Z, history_deadline_ms 600, pace_ms 0, session_gap_ms 0, task_deadline_ms 300
- permissions: digest b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2, value not stated
- evidence: digest c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3, value not stated
- model: digest d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4, value not stated
- budget: context_window_tokens 32000, task_budgets (hard_deadline_ms 300, max_model_calls 8, max_no_progress_iterations 3, max_tokens_in 20000, max_tokens_out 2000, max_tool_calls 8)
- start 1 of 2 of this workflow: 2026-01-01T02:03:04Z, kind held_out; cause: the first start; end: an invented arm stored no memory
- start 2 of 2 of this workflow: 2026-01-02T03:04:05Z, kind held_out; cause: the arm of the first start stored no memory; end: whole

## What ran

- invented-harness, invented-workflow, fresh: ran: the harness alone (`none`), `eidnara`; not asked for: `keyed`, `eidnara_off`, `eidnara_light`, `eidnara_no_notes`
- invented-harness, invented-workflow, aged: ran: `keyed`, `eidnara`; not asked for: the harness alone (`none`), `eidnara_off`, `eidnara_light`, `eidnara_no_notes`
- invented-second, invented-workflow, fresh: ran: `eidnara`; not asked for: the harness alone (`none`), `keyed`, `eidnara_off`, `eidnara_light`, `eidnara_no_notes`
- invented-second, invented-workflow, aged: ran: the harness alone (`none`); asked for and left no record: `eidnara`; not asked for: `keyed`, `eidnara_off`, `eidnara_light`, `eidnara_no_notes`
- invented-third, invented-workflow, fresh: asked for and left no record: `eidnara_off`; not offered: `keyed`; not asked for: the harness alone (`none`), `eidnara`, `eidnara_light`, `eidnara_no_notes`
- invented-third, invented-workflow, aged: ran: `eidnara_off`; not offered: `keyed`; not asked for: the harness alone (`none`), `eidnara`, `eidnara_light`, `eidnara_no_notes`

7 of 9 arms that this run was asked for in this workflow left a record. The manifest does not say why a means was not asked for.

This step writes no report where two records of a cell of this workflow differ in `time`, `permissions`, `evidence`, `model`, the budget or the words of a task. So the records of a cell state equal inputs and the same tasks; the tools can differ by means under one `permissions`. The step does not measure what an arm did with them, and it does not hold a record against the manifest's digests above.

- invented-harness, fresh against aged: equal in time, permissions, evidence, model, budget, the words of the tasks
- invented-second, fresh against aged: equal in time, permissions, evidence, model, budget, the words of the tasks

## What each arm lived

An installation by the README alone answers every search from the stored rows, since it holds no admission record.

### invented-harness, fresh, none

- sandbox: on
- sessions: not stated
- waits for the work that a turn left: not stated
- tasks: 4 answered, 0 not answered
- scripted work turns: not stated
- answered right, of the tasks whose value stands in their own request: 1 of 1

### invented-harness, fresh, eidnara

- sandbox: on
- search route: production; the daemon reported it admitted; the fused route answered 2 of 3 searches
- The figures of this arm are on the production route and are no figures of an installation by the README alone.
- stored memories: fresh project count 12, aged project count 31
- sessions: 2, which stood open for 9000 ms together, 4000 ms of it the driver's own pauses
- waits for the work that a turn left: not stated
- tasks: 4 answered, 0 not answered
- scripted work turns: 3 calls, about 1536 input tokens (an estimate from the requests' bytes), not priced
- answered right, of the tasks whose value stands in their own request: 1 of 1

### invented-harness, aged, keyed

- sandbox: not stated
- sessions: not stated
- waits for the work that a turn left: not stated
- tasks: 4 answered, 0 not answered
- scripted work turns: not stated
- answered right, of the tasks whose value stands in their own request: 1 of 1

### invented-harness, aged, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: production; the daemon reported it refused (no_manifest); the fused route answered 0 of 2 searches
- stored memories: fresh project count 12, aged project count 31
- sessions: not stated
- waits for the work that a turn left: not stated
- tasks: 3 answered, 1 not answered
- 1 of 4 tasks got no answer; each is counted as not correct in the scores below.
- 1 of 4 tasks was stopped at `hard_deadline_ms`
- scripted work turns: 4 calls, 2100 input tokens (measured), not priced
- answered right, of the tasks whose value stands in their own request: 1 of 1

### invented-second, fresh, eidnara

- sandbox: on
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 0, aged project not stated
- stored no memory: the figures of this arm are of an empty store
- sessions: not stated
- waits for the work that a turn left: not stated
- tasks: 4 answered, 0 not answered
- scripted work turns: not stated
- answered right, of the tasks whose value stands in their own request: 0 of 1

### invented-second, aged, none

- sandbox: not stated
- sessions: not stated
- waits for the work that a turn left: not stated
- tasks: 4 answered, 0 not answered
- scripted work turns: not stated
- answered right, of the tasks whose value stands in their own request: 1 of 1

### invented-third, aged, eidnara_off

- sandbox: on
- search route: production; the daemon reported it admitted; the fused route answered 0 of 0 searches
- The figures of this arm are on the production route and are no figures of an installation by the README alone.
- sessions: not stated
- waits for the work that a turn left: not stated
- tasks: 4 answered, 0 not answered
- scripted work turns: not stated
- answered right, of the tasks whose value stands in their own request: 1 of 1

No memory is needed for a task whose value stands in the session that asks or in the project's files. An arm that misses many of them was read by a model that cannot do the work, and its other figures say little: one that gives no value has the best share of stale answers that there is, and the least cost. So no bound is met that reads an arm which answered none of them, and where no arm answers one of them right, no bound of the run is. In both cases the command ends as not whole. Of these tasks no arm answered right: 0

## The scores

- each arm was lived once, so this run alone does not say how far two runs of one arm differ: `eval:compare:spread` lays a second run beside it, lived in the other order, and a bound stands only where both say so

**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under `product_calls` and `upkeep_tokens`, for the tasks and the turns of history together, and `history_upkeep` says how much of the two was the history's. `harness_history` is what the harness itself asked of the model for the turns of history, its compactions and its titles, and is in no other score: an arm without Eidnara sums up its own history there, and one with the plugin leaves that to the product, whose summaries stand under `history_upkeep`. So what an arm's history cost is what stands under `history_upkeep` and `harness_history` together. Under `index_upkeep`, `size` is what the daemon's stores hold at the last task, the count of their pages times the size of one, and a bound on `index_upkeep` is on it; a record that leaves it out has no such figure. `store` is the bytes of their files at that moment, and `processor_ms` is a running total of the daemon and not of the tasks. `indexes` names each search index that stood behind some turn, with the largest size it was seen at and how long it stood. More is better for `correctness`, and less for every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced value reached the model. `eidnara_off` is Eidnara installed with its memory turned off: `eidnara_off` less `none` is what the installation adds, and `eidnara` less `eidnara_off` is what memory adds. In `correctness` that is the sum of two counts, which can cancel: the values that memory gave where they were right, and those that it gave where nothing was settled, which `unsettled_answered` counts beside it. Neither difference holds for `processor_ms`: it is the daemon's own process since its start, `none` has no such figure, and the plugin's processor time inside the harness is in no figure.

`correctness`: the tasks whose answer gives the current value, or the abstain word where nothing was settled or holds any more, over all tasks; a task that was stopped is not correct, whatever its row holds. `controls`: those of them whose value stands in the session that asks or in the project's files, over the tasks of that kind. `unsettled_answered`: the tasks with nothing settled that were answered in time with other words than the abstain word, over the tasks of that kind: a value where none was right, or a refusal in free words, which `correctness` counts as an answer that is not correct and `lost` names no stage for. Behind it stands each stage ahead of the answer whose text holds the answer's words, with their count: `final_action` counts the answers that no seen stage ahead holds, and `indeterminate` the stages that were not seen. A scripted model answers by the labels and gives no such value, so in a run of one the count is zero whatever memory served. `stale_answers`: the tasks whose answer gives a replaced value, whatever else it names, over the tasks with a replaced value in that project. An answer gives the value that is its last line alone behind a whole sentence; where no value is, it gives the one that it names with no word of doubt ahead of it, such as `not`, `whether` or `or`, if it names each other only as an aside, as in `, not` or `(was`. Behind the shares, `cannot_tell` counts the answers that neither rule settles and that name the value which that share is of: none of them is correct or stale, and a bound that hangs on them reads `cannot_tell`. `answered` counts the tasks of that share that were answered with other words than the abstain word, or with a replaced value: beside a low `answered`, a low share of stale answers says that the arm gave few values, and not that it gave current ones. `missed_evidence`: the tasks whose model input was not seen to hold the needed value, over the tasks that need one, whatever the answer was. Of a task whose value an earlier session stated it reads what memory put ahead of the session and what stands from the task's own prompt on, so that what an earlier task's search left in the request counts for none; a record of before 2 January 2027 is read whole. `unseen_inputs` counts those among them whose input was not seen at all. `background_inputs` counts the tasks whose input holds a value that an earlier session stated, where the input of the harness alone holds it too: that arm has no memory, so the word stood there for another reason, such as a prompt that lists it. Such a task does not show that its evidence reached the model. `leftover_inputs` counts the missed tasks whose whole request holds the value all the same, since an earlier task of the session had left it there, where the model could read it. So the share lies between the one printed without these and without the unseen ones, and the one with the background added, and a bound is judged on that range. Where the input of the harness alone was not seen, or the cell has no such arm, each task of an earlier session's evidence counts as background. `duplicate_actions`: the tool calls asked for again within one task, past the first of each key, summed over the tasks. `repeated_actions`: the keys that a task asked for and an earlier task of the arm had asked for too, summed over the tasks. `lost`: each task that needed a value and missed it, at the first stage that lacks the value, counting from the stage where the task's evidence enters, and at the final action where the answer names it and gives a replaced one; `indeterminate` where no seen stage settles it. `calls_missing_a_figure`: the model calls of which the record lacks a token figure. `docs/evaluator.md` defines each under 'The scoring of a run'.

No figure says how often a request held both a replaced value and the current one. `duplicate_effects` is another count: it comes from the isolation cases. Under `index_upkeep`, `wal` is the size of the write-ahead logs at the last task. A checkpoint can change it, so a difference in `wal` between two arms is no measure of work done.

A task with no answer is not correct and is not stale. A stopped task is not correct, and is stale by the answer that its row holds. Its own duplicate actions, calls and tokens are of what it did until the stop; those of its arm hold the later tasks too.

### invented-harness, fresh

| means | none | eidnara |
| --- | --- | --- |
| calls | model_calls 4, tool_calls 0 | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 1, product 1 |
| controls | 1/1 | 1/1 |
| correctness | 2/4, cannot_tell 0, unsettled_answered 0/1 | 4/4, cannot_tell 0, unsettled_answered 0/1 |
| duplicate_actions | 0 | 0 |
| harness_history | lower_bound false, model_calls 1, tokens_in 900, tokens_out 40 | not stated |
| history_upkeep | none | estimated false, lower_bound false, product_calls 2, tokens_in 350, tokens_out 35 |
| index_upkeep | none | index (processor_ms 13, product_calls 4, size 8192, store (file 4096, shm 0, wal 1536)) |
| indexes | none stood | (bytes 2048, name eidnara/lifecycle/generations/invented, stood_ms 7000), (bytes 1024, name search-lifecycle/replacement/search, stood_ms 500) |
| latency | p50 60 ms, p95 80 ms (4 tasks, 0 stopped) | p50 95 ms, p95 105 ms (4 tasks, 0 stopped) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0, background_inputs 0, leftover_inputs 0 | 0/3, unseen_inputs 0, background_inputs 0, leftover_inputs 0 |
| repeated_actions | 0 | 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/1, cannot_tell 0, answered 0 | 0/1, cannot_tell 0, answered 1 |
| tokens | lower_bound false, tokens_in 460, tokens_out 23 | lower_bound true, tokens_in 1260, tokens_out 22 |
| upkeep_tokens | none | lower_bound true, tokens_in 500, tokens_out 45 |

### invented-harness, aged

| means | keyed | eidnara |
| --- | --- | --- |
| calls | model_calls 5, tool_calls 3 | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 1, product 0 |
| controls | 1/1 | 1/1 |
| correctness | 3/4, cannot_tell 0, unsettled_answered 0/1 | 2/4, cannot_tell 0, unsettled_answered 0/1 |
| duplicate_actions | 1 | 0 |
| harness_history | not stated | not stated |
| history_upkeep | estimated false, lower_bound false, product_calls 0, tokens_in 0, tokens_out 0 | not stated; `product_calls` and `upkeep_tokens` are at least what stands here |
| index_upkeep | log (bytes 800) | index (processor_ms 13, product_calls 1, size 12288, store (file 8192, shm 0, wal 1536)) |
| indexes | not stated | not stated |
| latency | p50 145 ms, p95 155 ms (4 tasks, 0 stopped) | p50 125 ms, p95 at least 300 ms (4 tasks, 1 stopped) |
| lost | capture 1, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 1/3, unseen_inputs 0, background_inputs 1, leftover_inputs 0 | 2/3, unseen_inputs 0, background_inputs 0, leftover_inputs 0 |
| repeated_actions | 0 | 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 1, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2, cannot_tell 0, answered 2 | 1/2, cannot_tell 0, answered 2 |
| tokens | lower_bound false, tokens_in 1100, tokens_out 28 | lower_bound true, tokens_in 1660, tokens_out 22 |
| upkeep_tokens | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound true, tokens_in 160, tokens_out 12 |

### invented-second, fresh

| means | eidnara |
| --- | --- |
| calls | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 |
| controls | 0/1 |
| correctness | 1/4, cannot_tell 0, unsettled_answered 0/1 |
| duplicate_actions | 0 |
| harness_history | not stated |
| history_upkeep | estimated false, lower_bound false, product_calls 0, tokens_in 0, tokens_out 0 |
| index_upkeep | index (processor_ms 13, product_calls 0, store (file 1024, shm 0, wal 1536)) |
| indexes | none stood |
| latency | p50 55 ms, p95 65 ms (4 tasks, 0 stopped) |
| lost | capture 2, final_action 1, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0, background_inputs 0, leftover_inputs 0 |
| repeated_actions | 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/1, cannot_tell 0, answered 0 |
| tokens | lower_bound false, tokens_in 445, tokens_out 20 |
| upkeep_tokens | lower_bound false, tokens_in 0, tokens_out 0 |

### invented-second, aged

| means | none |
| --- | --- |
| calls | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 |
| controls | 1/1 |
| correctness | 2/4, cannot_tell 0, unsettled_answered 0/1 |
| duplicate_actions | 0 |
| harness_history | not stated |
| history_upkeep | none |
| index_upkeep | none |
| indexes | not stated |
| latency | p50 55 ms, p95 65 ms (4 tasks, 0 stopped) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0, background_inputs 0, leftover_inputs 0 |
| repeated_actions | 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2, cannot_tell 0, answered 1 |
| tokens | lower_bound false, tokens_in 445, tokens_out 23 |
| upkeep_tokens | none |

### invented-third, aged

| means | eidnara_off |
| --- | --- |
| calls | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 |
| controls | 1/1 |
| correctness | 2/4, cannot_tell 0, unsettled_answered 0/1 |
| duplicate_actions | 0 |
| harness_history | not stated |
| history_upkeep | none |
| index_upkeep | none |
| indexes | not stated |
| latency | p50 55 ms, p95 65 ms (4 tasks, 0 stopped) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0, background_inputs 0, leftover_inputs 0 |
| repeated_actions | 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2, cannot_tell 0, answered 1 |
| tokens | lower_bound false, tokens_in 445, tokens_out 23 |
| upkeep_tokens | none |

### Fault cases

This table is the checkout's list of its tests and no record of this run. An arm of the run can meet a condition outside these rows, such as an arm with Eidnara off or a task whose value was corrected, and the tables above show those. Of the checkout's tests a run can start the isolation cases and the older-store test alone, and this report found results of: two-users, two-overlapping-teams, two-organizations, shared-project, revoked-membership, identical-names-across-organizations.

| case | evidence | runs | exercises | gap | closes |
| --- | --- | --- | --- | --- | --- |
| invented-crash | invented/tests/crash.rs::a_killed_child_recovers | gates | Kills an invented child \| and opens its store again. | - | - |
| invented-crash | invented/tests/crash.rs::a_lost_reply_is_read_back | budget | Loses an invented reply. | - | - |
| invented-replay | - | none | - | No invented test replays a turn. | #0 T0 |

### Verdicts

- cost (calls_beside_none not_measured, tokens not_met), quality (answers not_measured, stale_when_aged met)

### Isolation cases

Disclosures by a sentence of the contract, in which a text or a record's existence ends with a party outside the case: 0 (none); disclosures that depart from the contract: 2.

| case | records | not run | records differ | stands |
| --- | --- | --- | --- | --- |
| two-users | build, fixture | none | (1.1) | yes |
| two-overlapping-teams | build | none | none | yes |
| two-organizations | build | none | none | yes |
| shared-project | build | none | none | yes |
| revoked-membership | build | none | none | yes |
| identical-names-across-organizations | build | none | none | yes |

- probes read from the fixture daemon's record: none
- probes that looked for what an act leaves behind: 4 (1.8, 5.1, 5.2, 6.1), in answers: 1, rows: 2, files: 2, client: 0; settled by a sentence of the contract: none; could count for retention: 4

Each of these looks comes right behind its act, but for 5.11 and 6.29, which look behind one further call, a Read of the record that went and a message that is handed in, for 1.22, 1.29, 1.30, 5.8, 5.12 and 6.34, whose erase is sent again for up to a minute on a build, and for 1.30, which looks again behind a later pass of the served session and, on a build alone, behind a restart of the daemon. The search reads the data root alone, and sees no text in base64, in a compressed log or among the terms of a search index.

- unauthorized_disclosures: 2; by a sentence of the contract: 0
- prohibited_retention: 3
- duplicate_effects: 1
- registered, and in none of these classes: 3.2

## Limits

- A capture read sees the asking project alone, so a missed value whose rule is stored under another root counts as lost at capture where its label enters there.
- The searches counted are those whose result a task's last request holds, and one that the fused route answered with nothing counts as not fused.
- A grade goes by the value as a whole word in the answer and by no act.
- The score `tokens` counts a token read from the provider's cache and one written to it alike, so a means that writes the cache more often can cost more at an equal score.
