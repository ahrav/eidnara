# Report of a comparison run

## What the run was

- workflow of this report: h517-trial-workflow
- kind: not stated
- build: kind present, sha256 1bfad3910ad44c4394aa206988ab5508c539199cc7cdbc10be267b2a472be91d
- checkout: clean true, commit 04aa09b269c69e9422a0215b43b8c2c1ea6d8fc6
- start: 2027-01-01T07:52:13.394Z
- host revision: not stated
- contract version: not stated
- binaries: (digest (kind present, sha256 aab0a58cd7fc5a1f17495b76c08e79989d331653d8b63156aca2f6e9e36d1173), name opencode), (digest (kind present, sha256 1bfad3910ad44c4394aa206988ab5508c539199cc7cdbc10be267b2a472be91d), name direct_host_fixture), (digest (kind present, sha256 58106afecc8ba0a1e632f7be9477e9c105b5b3eb6e5a037b69fcacc00c54877a), name eval_runner), (digest (kind present, sha256 9fd36f87e4b90b07632b987a2e4ec81ca15a62c81bf983190cea6d715be2ad74), name bun), (digest (kind present, sha256 8dc77626dfb7f7858d26d4478de42dfc64b63731b71662e8cb5d92e6f385cfa4), name packages/opencode-plugin/dist/index-644n1d3v.js), (digest (kind present, sha256 1ea4ba97b15b877ea4932f29e611bf19cc9159d400b2193e2b793c8b5e06eac1), name packages/opencode-plugin/dist/index.js), (digest (kind present, sha256 40d1dc7b1c4fc0a4afde5e4d16b858ce7504460f1ae7fe43d08ed426b5aae1b3), name packages/opencode-plugin/dist/prompt-context-cnrxc43s.js), (digest (kind present, sha256 e0bb330afc8fd73d7f4f252d4905b0d85eb164a809c56976eb34f91c3f18f58a), name packages/opencode-plugin/dist/safe-notification-target-sy3stdmv.js), (digest (kind present, sha256 61ce0a267782d4b39ccc08c29080c0f644f2e5f2cce0999a73b24c155b9a62b9), name packages/pi-plugin/dist/index-3qw3p46r.js), (digest (kind present, sha256 7866c01d53ea643f698076311f22b5a532b74aa3c0447bf796d82ee688048d14), name packages/pi-plugin/dist/index-rv132dny.js), (digest (kind present, sha256 a70a2ae5e640076be09bf5560b80d680154ba40dcf3111c9dfae989cb9c97702), name packages/pi-plugin/dist/index.js), (digest (kind present, sha256 e1f4c0fff2d275f50d1d44182a070c4938a1df8a8a0c32c8c72e6e0827ede059), name packages/pi-plugin/dist/prompt-context-6kagc2j6.js), (digest (kind present, sha256 138d2e1fd9121b75f0e31c1a0b68447adf46604ff98554ac0a966dbaa303ec37), name packages/pi-plugin/dist/safe-notification-target-18czba43.js), (digest (kind present, sha256 961bb689f63eed700bcea8db095d666c6d71d3ad4b58919b2a8462aa8fa7d5f7), name packages/pi-plugin/dist/subagent-entry.js)
- harnesses: opencode 1.19.6
- workflows: h517-trial-workflow
- time: digest 5ca4c4380449e78cd185d7d1c2bf8eef7270f803f40c7a99c9f4c2e53bcaecae, value commit_date (aged 2026-01-02T03:04:05Z, fresh 2026-01-02T03:04:05Z), history_deadline_ms 120000, pace_ms 0, session_gap_ms 0, task_deadline_ms 120000
- permissions: digest bf1d23b253902fb795b53ea583e7476a7fd81829f9ccc67e83c6982d8549c031, value principal the user that runs the driver, sandbox off, tools (opencode (eidnara (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), eidnara_off (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (eidnara_note), (eidnara_reduce), (eidnara_search), keyed (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), (keyed_lookup), (keyed_search), none (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write))), workspace a directory of the arm's own, which holds the project's files
- evidence: digest 15a908017f26f35a329311b94004beab4e36a1a065c5d1839429f1ef0c4d086a, value project (aged 01465e99db86df346f9a36d217d38c78b6d2ea7aed45187c7ce485f17160aa3b, fresh ded9933744ca391673550dc08e88d4dff21dd72348faa0cd174afe888a1fe56c), workflow 685ae5ee8cd2a51bea9c4a84d9c54f610741d548ad0ba39aeee984560fb930f6
- model: digest ccfd02f0353a5142ca9346f9711e7c2135bbca177ca6fbd125ee8ab3c4d8f79e, value harness (identifier invented.scripted-model-v1, output_tokens 4096), product (identifier invented.scripted-model-v1)
- budget: context_window_tokens 180000, task_budgets (hard_deadline_ms 120000, max_model_calls 8, max_no_progress_iterations 3, max_tokens_in 200000, max_tokens_out 8192, max_tool_calls 8)

## What ran

- opencode, h517-trial-workflow, fresh: ran: the harness alone (`none`), `keyed`, `eidnara`; asked for and left no record: `eidnara_off`
- opencode, h517-trial-workflow, aged: asked for and left no record: the harness alone (`none`), `keyed`, `eidnara`, `eidnara_off`

3 of 8 arms that this run was asked for in this workflow left a record. The manifest does not say why a means was not asked for.

This step writes no report where two records of a cell of this workflow differ in `time`, `permissions`, `evidence`, `model`, the budget or the words of a task. So the records of a cell state equal inputs and the same tasks; the tools can differ by means under one `permissions`. The step does not measure what an arm did with them, and it does not hold a record against the manifest's digests above.


## What each arm lived

An installation by the README alone answers every search from the stored rows, since it holds no admission record.

### opencode, fresh, none

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 81857 input tokens (an estimate from the requests' bytes), not priced

### opencode, fresh, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 84186 input tokens (an estimate from the requests' bytes), not priced

### opencode, fresh, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 4, aged project not stated
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 133035 input tokens (an estimate from the requests' bytes), not priced

## The scores

- each arm was lived once; this run does not measure how far two runs of one arm differ
- `upkeep_tokens`: the product's calls behind the turns of history stand in no figure of this report

**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under `product_calls` and `upkeep_tokens`, also for the tasks alone. Under `index_upkeep`, `store` is bytes on disk at the last task, and `processor_ms` is a running total of the daemon and not of the tasks. More is better for `correctness`, and less for every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced value reached the model.

`correctness`: the tasks whose answer holds the current value, or the abstain word where nothing was settled, over all tasks; a task that was stopped is not correct, whatever its row holds. `missed_evidence`: the tasks whose model input was not seen to hold the needed value, over the tasks that need one, whatever the answer was; `unseen_inputs` counts those among them whose input was not seen at all. `stale_answers`: the tasks whose answer names a replaced value and neither the current one nor, where nothing was settled, the abstain word, over the tasks with a replaced value in that project. `duplicate_actions`: the tool calls asked for again within one task, past the first of each key, summed over the tasks. `lost`: each task that needed a value and was not correct, at the first stage that lacks the value, counting from the stage where the task's evidence enters; `indeterminate` where no seen stage settles it. `calls_missing_a_figure`: the model calls of which the record lacks a token figure. `docs/evaluator.md` defines each under 'The scoring of a run'.

An answer that names both a replaced value and the current one counts as correct where no limit stopped its task, and no figure says how often a request held both. A tool call that an earlier task asked for too is in `calls`, and `duplicate_actions` does not count it for that: it counts within one task alone. `duplicate_effects` is another count: it comes from the isolation cases. Under `index_upkeep`, `wal` is the size of the write-ahead logs at the last task. A checkpoint can change it, so a difference in `wal` between two arms is no measure of work done.

### opencode, fresh

| means | none | keyed | eidnara |
| --- | --- | --- | --- |
| calls | model_calls 4, tool_calls 0 | model_calls 8, tool_calls 4 | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 2/4 | 4/4 | 4/4 |
| duplicate_actions | 0 | 0 | 0 |
| index_upkeep | none | log (bytes 1884) | index (processor_ms 1280, product_calls 4, store (file 1683456, shm 65536, wal 5681544)) |
| latency | p50 53 ms, p95 71 ms (4 tasks, 0 stopped) | p50 100 ms, p95 133 ms (4 tasks, 0 stopped) | p50 75 ms, p95 86 ms (4 tasks, 0 stopped) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 0/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/1 | 0/1 | 0/1 |
| tokens | lower_bound false, tokens_in 54859, tokens_out 335 | lower_bound false, tokens_in 115552, tokens_out 938 | lower_bound false, tokens_in 90052, tokens_out 333 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 21219, tokens_out 524 |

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
