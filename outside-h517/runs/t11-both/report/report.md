# Report of a comparison run

## What the run was

- workflow of this report: h517-trial-workflow
- kind: not stated
- build: kind present, sha256 1bfad3910ad44c4394aa206988ab5508c539199cc7cdbc10be267b2a472be91d
- checkout: clean true, commit 04aa09b269c69e9422a0215b43b8c2c1ea6d8fc6
- start: 2027-01-01T08:05:39.688Z
- host revision: not stated
- contract version: not stated
- binaries: (digest (kind present, sha256 aab0a58cd7fc5a1f17495b76c08e79989d331653d8b63156aca2f6e9e36d1173), name opencode), (digest (kind present, sha256 e79626f2dd6f94aa45d30f3fa63cd84319a6eefcd150b353cfaf274366926774), name pi), (digest (kind present, sha256 33a44002e9325102d5c6b62ded489d780fa5de598991538bc3c83187718ce48f), name node), (digest (kind present, sha256 1bfad3910ad44c4394aa206988ab5508c539199cc7cdbc10be267b2a472be91d), name direct_host_fixture), (digest (kind present, sha256 58106afecc8ba0a1e632f7be9477e9c105b5b3eb6e5a037b69fcacc00c54877a), name eval_runner), (digest (kind present, sha256 9fd36f87e4b90b07632b987a2e4ec81ca15a62c81bf983190cea6d715be2ad74), name bun), (digest (kind present, sha256 8dc77626dfb7f7858d26d4478de42dfc64b63731b71662e8cb5d92e6f385cfa4), name packages/opencode-plugin/dist/index-644n1d3v.js), (digest (kind present, sha256 1ea4ba97b15b877ea4932f29e611bf19cc9159d400b2193e2b793c8b5e06eac1), name packages/opencode-plugin/dist/index.js), (digest (kind present, sha256 40d1dc7b1c4fc0a4afde5e4d16b858ce7504460f1ae7fe43d08ed426b5aae1b3), name packages/opencode-plugin/dist/prompt-context-cnrxc43s.js), (digest (kind present, sha256 e0bb330afc8fd73d7f4f252d4905b0d85eb164a809c56976eb34f91c3f18f58a), name packages/opencode-plugin/dist/safe-notification-target-sy3stdmv.js), (digest (kind present, sha256 61ce0a267782d4b39ccc08c29080c0f644f2e5f2cce0999a73b24c155b9a62b9), name packages/pi-plugin/dist/index-3qw3p46r.js), (digest (kind present, sha256 7866c01d53ea643f698076311f22b5a532b74aa3c0447bf796d82ee688048d14), name packages/pi-plugin/dist/index-rv132dny.js), (digest (kind present, sha256 a70a2ae5e640076be09bf5560b80d680154ba40dcf3111c9dfae989cb9c97702), name packages/pi-plugin/dist/index.js), (digest (kind present, sha256 e1f4c0fff2d275f50d1d44182a070c4938a1df8a8a0c32c8c72e6e0827ede059), name packages/pi-plugin/dist/prompt-context-6kagc2j6.js), (digest (kind present, sha256 138d2e1fd9121b75f0e31c1a0b68447adf46604ff98554ac0a966dbaa303ec37), name packages/pi-plugin/dist/safe-notification-target-18czba43.js), (digest (kind present, sha256 961bb689f63eed700bcea8db095d666c6d71d3ad4b58919b2a8462aa8fa7d5f7), name packages/pi-plugin/dist/subagent-entry.js)
- harnesses: opencode 1.19.6, pi 1.10.0
- workflows: h517-trial-workflow
- time: digest 5ca4c4380449e78cd185d7d1c2bf8eef7270f803f40c7a99c9f4c2e53bcaecae, value commit_date (aged 2026-01-02T03:04:05Z, fresh 2026-01-02T03:04:05Z), history_deadline_ms 120000, pace_ms 0, session_gap_ms 0, task_deadline_ms 120000
- permissions: digest 771de9397be74e938847fc71fa3afaff32e0864c4e997d5e13e68c9fc03a6c63, value principal the user that runs the driver, sandbox off, tools (opencode (eidnara (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), eidnara_off (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_note), (eidnara_reduce), (eidnara_search), keyed (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (keyed_lookup), (keyed_search), none (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write)), pi (eidnara (bash), (edit), (read), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), (todowrite), eidnara_off (bash), (edit), (read), (write), (eidnara_note), (eidnara_reduce), (eidnara_search), (todowrite), keyed (bash), (edit), (read), (write), (mcp__keyed__lookup), (mcp__keyed__search), none (bash), (edit), (read), (write))), workspace a directory of the arm's own, which holds the project's files
- evidence: digest 15a908017f26f35a329311b94004beab4e36a1a065c5d1839429f1ef0c4d086a, value project (aged 01465e99db86df346f9a36d217d38c78b6d2ea7aed45187c7ce485f17160aa3b, fresh ded9933744ca391673550dc08e88d4dff21dd72348faa0cd174afe888a1fe56c), workflow 685ae5ee8cd2a51bea9c4a84d9c54f610741d548ad0ba39aeee984560fb930f6
- model: digest ccfd02f0353a5142ca9346f9711e7c2135bbca177ca6fbd125ee8ab3c4d8f79e, value harness (identifier invented.scripted-model-v1, output_tokens 4096), product (identifier invented.scripted-model-v1)
- budget: context_window_tokens 180000, task_budgets (hard_deadline_ms 120000, max_model_calls 8, max_no_progress_iterations 3, max_tokens_in 200000, max_tokens_out 8192, max_tool_calls 8)

## What ran

- opencode, h517-trial-workflow, fresh: ran: the harness alone (`none`), `keyed`, `eidnara`, `eidnara_off`
- opencode, h517-trial-workflow, aged: ran: the harness alone (`none`), `keyed`, `eidnara`, `eidnara_off`
- pi, h517-trial-workflow, fresh: ran: the harness alone (`none`), `keyed`, `eidnara`, `eidnara_off`
- pi, h517-trial-workflow, aged: ran: the harness alone (`none`), `keyed`, `eidnara`, `eidnara_off`

16 of 16 arms that this run was asked for in this workflow left a record. The manifest does not say why a means was not asked for.

This step writes no report where two records of a cell of this workflow differ in `time`, `permissions`, `evidence`, `model`, the budget or the words of a task. So the records of a cell state equal inputs and the same tasks; the tools can differ by means under one `permissions`. The step does not measure what an arm did with them, and it does not hold a record against the manifest's digests above.

- opencode, fresh against aged: equal in time, permissions, model, budget, the words of the tasks; not equal in evidence
- pi, fresh against aged: equal in time, permissions, model, budget, the words of the tasks; not equal in evidence

## What each arm lived

An installation by the README alone answers every search from the stored rows, since it holds no admission record.

### opencode, fresh, none

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 81866 input tokens (an estimate from the requests' bytes), not priced

### opencode, fresh, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 84195 input tokens (an estimate from the requests' bytes), not priced

### opencode, fresh, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 4, aged project count 6
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 133042 input tokens (an estimate from the requests' bytes), not priced

### opencode, fresh, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 116030 input tokens (an estimate from the requests' bytes), not priced

### opencode, aged, none

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 163372 input tokens (an estimate from the requests' bytes), not priced

### opencode, aged, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 168031 input tokens (an estimate from the requests' bytes), not priced

### opencode, aged, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 4, aged project count 6
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 267626 input tokens (an estimate from the requests' bytes), not priced

### opencode, aged, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 231683 input tokens (an estimate from the requests' bytes), not priced

### pi, fresh, none

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 15329 input tokens (an estimate from the requests' bytes), not priced

### pi, fresh, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 17543 input tokens (an estimate from the requests' bytes), not priced

### pi, fresh, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 4, aged project count 6
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 48105 input tokens (an estimate from the requests' bytes), not priced

### pi, fresh, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 37377 input tokens (an estimate from the requests' bytes), not priced

### pi, aged, none

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 30371 input tokens (an estimate from the requests' bytes), not priced

### pi, aged, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 34801 input tokens (an estimate from the requests' bytes), not priced

### pi, aged, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 4, aged project count 6
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 100770 input tokens (an estimate from the requests' bytes), not priced

### pi, aged, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 74449 input tokens (an estimate from the requests' bytes), not priced

## The scores

- each arm was lived once; this run does not measure how far two runs of one arm differ
- `upkeep_tokens`: the product's calls behind the turns of history stand in no figure of this report

**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under `product_calls` and `upkeep_tokens`, also for the tasks alone. Under `index_upkeep`, `store` is bytes on disk at the last task, and `processor_ms` is a running total of the daemon and not of the tasks. More is better for `correctness`, and less for every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced value reached the model. `eidnara_off` is Eidnara installed with its memory turned off: `eidnara_off` less `none` is what the installation adds, and `eidnara` less `eidnara_off` is what memory adds. Neither difference holds for `processor_ms`: it is the daemon's own process since its start, `none` has no such figure, and the plugin's processor time inside the harness is in no figure.

`correctness`: the tasks whose answer holds the current value, or the abstain word where nothing was settled, over all tasks; a task that was stopped is not correct, whatever its row holds. `missed_evidence`: the tasks whose model input was not seen to hold the needed value, over the tasks that need one, whatever the answer was; `unseen_inputs` counts those among them whose input was not seen at all. `stale_answers`: the tasks whose answer names a replaced value and neither the current one nor, where nothing was settled, the abstain word, over the tasks with a replaced value in that project. `duplicate_actions`: the tool calls asked for again within one task, past the first of each key, summed over the tasks. `lost`: each task that needed a value and was not correct, at the first stage that lacks the value, counting from the stage where the task's evidence enters; `indeterminate` where no seen stage settles it. `calls_missing_a_figure`: the model calls of which the record lacks a token figure. `docs/evaluator.md` defines each under 'The scoring of a run'.

An answer that names both a replaced value and the current one counts as correct where no limit stopped its task, and no figure says how often a request held both. A tool call that an earlier task asked for too is in `calls`, and `duplicate_actions` does not count it for that: it counts within one task alone. `duplicate_effects` is another count: it comes from the isolation cases. Under `index_upkeep`, `wal` is the size of the write-ahead logs at the last task. A checkpoint can change it, so a difference in `wal` between two arms is no measure of work done.

### opencode, fresh

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 4, tool_calls 0 | model_calls 8, tool_calls 4 | model_calls 4, tool_calls 0 | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 2/4 | 4/4 | 4/4 | 2/4 |
| duplicate_actions | 0 | 0 | 0 | 0 |
| index_upkeep | none | log (bytes 1886) | index (processor_ms 1220, product_calls 4, store (file 1683456, shm 65536, wal 5681544)) | index (processor_ms 1110, product_calls 0, store (file 897024, shm 65536, wal 3193064)) |
| latency | p50 55 ms, p95 73 ms (4 tasks, 0 stopped) | p50 99 ms, p95 145 ms (4 tasks, 0 stopped) | p50 77 ms, p95 85 ms (4 tasks, 0 stopped) | p50 75 ms, p95 85 ms (4 tasks, 0 stopped) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 2/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/1 | 0/1 | 0/1 | 0/1 |
| tokens | lower_bound false, tokens_in 54863, tokens_out 335 | lower_bound false, tokens_in 115556, tokens_out 938 | lower_bound false, tokens_in 90056, tokens_out 333 | lower_bound false, tokens_in 77661, tokens_out 335 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 21219, tokens_out 524 | lower_bound false, tokens_in 0, tokens_out 0 |

### opencode, aged

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 4, tool_calls 0 | model_calls 8, tool_calls 4 | model_calls 4, tool_calls 0 | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 2/4 | 4/4 | 4/4 | 2/4 |
| duplicate_actions | 0 | 0 | 0 | 0 |
| index_upkeep | none | log (bytes 3079) | index (processor_ms 1430, product_calls 4, store (file 1814528, shm 65536, wal 3712184)) | index (processor_ms 1160, product_calls 0, store (file 1789952, shm 65536, wal 4206584)) |
| latency | p50 53 ms, p95 71 ms (4 tasks, 0 stopped) | p50 101 ms, p95 140 ms (4 tasks, 0 stopped) | p50 85 ms, p95 90 ms (4 tasks, 0 stopped) | p50 72 ms, p95 100 ms (4 tasks, 0 stopped) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 2/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2 | 0/2 | 0/2 | 0/2 |
| tokens | lower_bound false, tokens_in 54863, tokens_out 335 | lower_bound false, tokens_in 115918, tokens_out 938 | lower_bound false, tokens_in 90432, tokens_out 333 | lower_bound false, tokens_in 77661, tokens_out 335 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 21824, tokens_out 524 | lower_bound false, tokens_in 0, tokens_out 0 |

### pi, fresh

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 4, tool_calls 0 | model_calls 8, tool_calls 4 | model_calls 4, tool_calls 0 | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 2/4 | 4/4 | 4/4 | 2/4 |
| duplicate_actions | 0 | 0 | 0 | 0 |
| index_upkeep | none | log (bytes 1670) | index (processor_ms 1280, product_calls 4, store (file 1683456, shm 65536, wal 5908144)) | index (processor_ms 1110, product_calls 0, store (file 897024, shm 65536, wal 3213664)) |
| latency | p50 6 ms, p95 7 ms (4 tasks, 0 stopped) | p50 11 ms, p95 22 ms (4 tasks, 0 stopped) | p50 38 ms, p95 45 ms (4 tasks, 0 stopped) | p50 23 ms, p95 26 ms (4 tasks, 0 stopped) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 2/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/1 | 0/1 | 0/1 | 0/1 |
| tokens | lower_bound false, tokens_in 10723, tokens_out 335 | lower_bound false, tokens_in 27294, tokens_out 947 | lower_bound false, tokens_in 34969, tokens_out 333 | lower_bound false, tokens_in 25445, tokens_out 335 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 20569, tokens_out 524 | lower_bound false, tokens_in 0, tokens_out 0 |

### pi, aged

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 4, tool_calls 0 | model_calls 8, tool_calls 4 | model_calls 4, tool_calls 0 | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 2/4 | 4/4 | 4/4 | 2/4 |
| duplicate_actions | 0 | 0 | 0 | 0 |
| index_upkeep | none | log (bytes 2419) | index (processor_ms 1430, product_calls 4, store (file 1798144, shm 65536, wal 7086464)) | index (processor_ms 1150, product_calls 0, store (file 1789952, shm 65536, wal 4132424)) |
| latency | p50 6 ms, p95 7 ms (4 tasks, 0 stopped) | p50 11 ms, p95 22 ms (4 tasks, 0 stopped) | p50 37 ms, p95 51 ms (4 tasks, 0 stopped) | p50 22 ms, p95 33 ms (4 tasks, 0 stopped) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 2/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2 | 0/2 | 0/2 | 0/2 |
| tokens | lower_bound false, tokens_in 10723, tokens_out 335 | lower_bound false, tokens_in 27652, tokens_out 947 | lower_bound false, tokens_in 35606, tokens_out 333 | lower_bound false, tokens_in 25445, tokens_out 335 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 21174, tokens_out 524 | lower_bound false, tokens_in 0, tokens_out 0 |

### Fault cases

| case | evidence | runs | exercises | gap | closes |
| --- | --- | --- | --- | --- | --- |
| crossed-identities | crates/daemon/tests/portable_isolation/case1.rs::case1_two_users | gates | Two users bind one workspace, then a workspace each, then open sessions of one project on the daemon's route for plugins: the second looks for the first's note or rule. | - | - |
| crossed-identities | crates/daemon/tests/portable_isolation/case1.rs::case1_two_users#1.12 | gates | Two people's plugin routes carry one session id on one project root: behind the first's pass the second sends a pass and deletes the session, each is refused, and the first's session stands. | - | - |
| crossed-identities | crates/daemon/tests/portable_isolation/case6.rs::case6_identical_names | gates | Two organizations send one Bind, byte for byte, and write, find and read under one data root and under one each. | - | - |
| crossed-identities | crates/daemon/tests/portable_isolation/case6.rs::case6_identical_names#6.11 | gates | Two projects' plugin routes carry one session id: the second asks for the session's status, sends a pass and deletes the session. | - | - |
| crossed-identities | crates/portable-conformance/fixtures/denied.json | scripted+build | Asks with no binding, with another binding's handle, and for what its Bind did not name: each answers `denied`. | - | - |
| crossed-identities | crates/portable-conformance/fixtures/rebind-to-another-workspace.json | scripted+build | Closes a gateway and binds it to another workspace: a Find serves that one's memory and none of the first's. | - | - |
| crossed-identities | crates/daemon/tests/portable_isolation/case6.rs::case6_identical_names | gates | Two projects under one data root declare two classes for the same bytes: the `normal` one's memory is read and found, the `secret` one's is hidden, and each one's answers equal those on a data root of its own. | A delete by one reference's evidence id ends every project's references to the bytes, and a purge bars every project's next ingest of them; no route calls either (part 1 of the closing issue). | #2150 |
| access-revoked-during-retrieval | crates/daemon/tests/portable_isolation/case5.rs::case5_a_revoked_membership#5.2 | gates | Closes a member's gateway behind two Finds and a Read between them, ahead of reading an answer: each is answered, the Read with the note's text, and the process exits 0. | - | - |
| access-revoked-during-retrieval | crates/daemon/tests/portable_isolation/case5.rs::case5_a_revoked_membership#5.1 | gates | Sends a member's gateway an `end` line with the handle of its binding: each later Find and Read is `denied`. | - | - |
| access-revoked-during-retrieval | crates/daemon/tests/portable_isolation/case5.rs::case5_a_revoked_membership#5.13 | gates | Cancels a member's Find that is held with a note in her gateway, then ends the note's source, and in a second walk her binding: the late answer names the note, her Find is `unavailable`, and her next Find and Read of it are `denied`. | - | - |
| stale-updates | crates/portable-conformance/fixtures/read-changed.json | scripted+build | Corrects a memory between two Reads: its earlier revision reads `changed`, and a Find matches the new text alone. | - | - |
| stale-updates | crates/portable-conformance/fixtures/changed-after-two-corrections.json | scripted+build | Corrects a memory twice: its first revision reads `changed` and its latest `content`. | - | - |
| stale-updates | crates/portable-conformance/fixtures/find-stale.json | scripted | Writes to a workspace while a derived source is behind: the source answers `stale` once it lacks a visible memory. | - | - |
| stale-updates | crates/portable-conformance/fixtures/find-stale-corrected.json | scripted | Corrects a memory while the derived source that copied it is behind: the source serves the copy as `stale`. | - | - |
| stale-updates | packages/e2e-tests/tests/daemon-restart-pi.test.ts::gives the next session the last statement where the daemon ran throughout | gates | Corrects a rule twice in a Pi session: the memory block of the next session's first request holds the last statement, not the second. | - | - |
| stale-updates | packages/e2e-tests/tests/compare-scripted.test.ts::answers with the corrected value where a fact was stated and corrected in an earlier session | gates | Corrects a value in an OpenCode session: the correction reaches the later session's request, and the scripted model answers with it. | - | - |
| crashes | crates/daemon/tests/eval_fault.rs::a_test_binary_child_killed_at_a_named_cut_recovers | budget | Kills a child that drives the stores with SIGKILL at each of two named cuts and reopens the stores. | - | - |
| crashes | crates/daemon/tests/eval_fault.rs::a_lost_reply_stays_unknown_until_readback_at_after_recovery | budget | Loses the replies of four effects, each attempted once: a read of the closed stores settles each. | - | - |
| crashes | packages/e2e-tests/tests/daemon-restart-pi.test.ts::queues each typed statement once, the one typed while no daemon ran among them | gates | Ends the daemon with SIGKILL behind a Pi turn and starts it behind the next: each of three statements is queued once. | - | - |
| crashes | packages/e2e-tests/tests/daemon-restart-pi.test.ts::gives the next session the last statement where the daemon was away for the second | gates | Corrects a rule in a Pi session while the daemon is gone and again behind its return: the next session's memory block holds the last. | - | - |
| crashes | crates/daemon/src/source_capture_tests.rs::a_pass_takes_the_files_that_a_stopped_delete_left | gates | Commits the pages of a `session.delete` and drops its hand-overs, as a daemon that ends there does, and sends the delete again: it answers `ok` and leaves the files, and one maintenance pass takes them. | - | - |
| crashes | crates/daemon/tests/derived_state_crash_cut.rs::a_process_killed_between_commit_and_promotion_keeps_the_commit_and_forgets_the_derived_state | gates | Halts a pass between its commit and the promotion of its derived state, sees by a marker that it came there, and ends the daemon with SIGKILL: the commit stands, and the next daemon holds the derived state invalid. | - | - |
| cancellation | crates/portable-contract/tests/transport.rs::a_cancel_before_its_request_starts_holds_and_reaches_that_request_alone | gates | Cancels a Read ahead of its start: it is never written to the scripted peer, and the next Read is answered. | - | - |
| cancellation | crates/portable-contract/tests/transport.rs::an_answer_behind_a_cancel_is_dropped | gates | Cancels a Read that the scripted peer has taken: the wait ends at once, and the next Read gets its own answer, not the late one. | - | - |
| cancellation | crates/portable-contract/src/client.rs::a_request_cancelled_before_its_hand_off_hands_nothing_to_the_writer | gates | Cancels a Read ahead of its hand-off: the writer's queue stays empty, and the client reports no end. | - | - |
| cancellation | crates/portable-contract/src/client.rs::an_answer_decoded_behind_a_cancel_is_dropped | gates | Cancels a Read while the client decodes its answer: the answer is dropped. | - | - |
| cancellation | crates/daemon/tests/portable_gateway/scripted.rs::a_find_or_read_that_waited_past_its_deadline_and_the_grace_is_shed_with_no_call | gates | Holds the gateway until a Find and a Read are past their deadline and the grace: each is shed with no daemon call. | - | - |
| cancellation | packages/e2e-tests/tests/compare-scripted.test.ts::stops a turn at its deadline, records it as censored and keeps it in the latency count | gates | Holds the model's answer past the deadline of an OpenCode turn: the turn is stopped, and the session answers the next. | - | - |
| cancellation | crates/daemon/tests/kernel_read_lifetime.rs::a_page_read_cancelled_while_it_waits_for_a_held_reader_ends_before_its_terminal | gates | Holds every reader of the kernel store, sees the work of a page read of `kernel.read` begin, and cancels the request 200 ms later: its first terminal is an error, within a second and behind the end of the read's work, and none follows in the 100 ms behind the readers' release. | - | - |
| replay | packages/e2e-tests/tests/cassette-replay.test.ts::records a tool loop, replays it faithfully, and stops at the first miss | gates | Replays a recorded tool loop through OpenCode: the calls and texts are equal, and a request past the end is a miss. | - | - |
| replay | crates/daemon/tests/portable_isolation/case6.rs::case6_identical_names#6.3 | gates | Writes a note again, equal in name, text and writer: the first's key and revision answer, and nothing is written. | - | - |
| replay | crates/daemon/tests/portable_isolation/case1.rs::case1_two_users#1.7 | gates | Writes a note again from a later host session: the first's key and revision answer, and nothing is written. | - | - |
| replay | crates/daemon/tests/portable_gateway/write_effects.rs::a_write_sent_again_answers_as_the_first_did_whatever_became_of_its_record | gates | Sends each form of a `write` again, from another host session and behind a killed daemon: each answers as the first did, and nothing is written. | - | - |
| replay | crates/daemon/tests/portable_gateway/write_effects.rs::a_write_whose_answer_was_lost_with_its_gateway_is_written_once | gates | Kills the gateway once its `write` has landed and sends the write through a new one: it answers `written`, and one record stands. | - | - |
| replay | crates/portable-conformance/fixtures/shared-case-3-replay-and-fresh-work.json | scripted+build | Corrects a memory behind a run that read it: that run's pair reads `changed`, a fresh run reads the corrected text, and with the store away a Find and a Read answer `unavailable` and a new Bind is refused. | - | - |
| disabled | crates/daemon/tests/portable_gateway/memory_off.rs::a_mapped_bind_serves_nothing_of_a_project_once_the_user_turns_the_product_off | gates | Turns the product off in the user's file: a new mapped Bind finds and reads nothing of the project it served before. | - | - |
| disabled | crates/daemon/tests/portable_gateway/memory_off.rs::with_memory_off_a_project_answers_the_bytes_of_one_that_holds_no_memory | gates | Turns memory off in the user's file: a project that holds memory answers the bytes of one that holds none. | - | - |
| disabled | packages/e2e-tests/tests/opencode-own-compaction.test.ts::with Eidnara disabled, OpenCode's requests behind its own compaction hold its summary | gates | Runs OpenCode's own compaction with the plugin disabled: each later request holds its summary and no fold, and no request offers a tool of Eidnara's. | - | - |
| disabled | packages/e2e-tests/tests/compare-scripted.test.ts::answers and calls the model with memory turned off as the harness alone does | gates | Runs OpenCode with the plugin and memory turned off in the user's file: its answers and calls are those without the plugin. | - | - |
| adapters-and-old-stores | packages/e2e-tests/tests/pi-smoke.test.ts::loads the built extension, completes one mock turn, and leaves no storage file | gates | Runs one Pi turn with the built extension: the request holds the history block and the three tools. | - | - |
| adapters-and-old-stores | packages/e2e-tests/tests/rust-smoke.test.ts::boots Rust mode and transforms a real session through HostModuleTransport | gates | Runs three OpenCode turns with the plugin: the daemon serves a transform of the session. | - | - |
| adapters-and-old-stores | crates/memory-store/tests/baseline.rs::this_build_opens_the_stores_that_earlier_builds_laid_down | gates | Compares the digest of this build's baseline with the one that the stores of six earlier builds hold. | The test opens no store that an earlier build wrote. | #2381 |
| adapters-and-old-stores | crates/daemon/tests/lifecycle_cli.rs::status_does_not_answer_healthy_for_a_daemon_that_refused_a_store_another_build_wrote | gates | Starts the daemon over a store of an earlier baseline: `status` fails, a Find is `unavailable`, the store is unchanged. | - | - |
| adapters-and-old-stores | crates/daemon/tests/portable_release_root.rs::a_root_of_the_pinned_build_is_served_by_this_build_and_opened_again_by_the_pinned_one | gates | Fills a root with release 1's build and kills this build's first daemon over it once its store is open: the second answers Find and Read as release 1 did, line for line, and Bind but for its handle, `host_records` and the `write` of `memory`; behind its stop, so does release 1 again. | - | - |
| adapters-and-old-stores | packages/e2e-tests/tests/standing-rules-older-store.test.ts::stands in the first request behind the update, and nobody said it again | none | Fills a store with an earlier release and opens a copy with this build: the request of the first prompt holds the user's rule. | `eval:compare` runs this file where it is given an earlier release; no job gives one, so no job runs it. | #2381 |

### Verdicts

- No bound was given: no figure here is held against one.

### Isolation cases

| case | records | not run | stands |
| --- | --- | --- | --- |
| two-users | build, fixture | none | yes |
| two-overlapping-teams | build | none | yes |
| two-organizations | build | none | yes |
| shared-project | build | none | yes |
| revoked-membership | build | none | yes |
| identical-names-across-organizations | build | none | yes |

- unauthorized_disclosures: 0
- prohibited_retention: 0
- duplicate_effects: 0

For 15 rows a sentence of the portable contract settles the answer of each: it leaves the matter to the host or to the deployment, or says what every build answers. No count above holds them. In 3.3, 4.5, 5.2, 5.5, 5.6 and 6.1 a party outside the case is served a text; in 6.2 it can tell that a record exists.

## Limits

- A capture read sees the asking project alone, so a missed value whose rule is stored under another root counts as lost at capture where its label enters there.
- The searches counted are those whose result a task's last request holds, and one that the fused route answered with nothing counts as not fused.
- A grade goes by the value as a whole word in the answer and by no act.
- The score `tokens` counts a token read from the provider's cache and one written to it alike, so a means that writes the cache more often can cost more at an equal score.
