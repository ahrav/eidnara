# Report of a comparison run

## What the run was

- workflow of this report: tide-gauge
- kind: not stated
- build: kind present, sha256 9cbe75939fb45b04a83343ba53764ac87d18464c7c882053c7c446a3efe648bb
- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8
- start: 2026-12-30T11:06:27.465Z
- host revision: not stated
- contract version: not stated
- binaries: (digest (kind present, sha256 aab0a58cd7fc5a1f17495b76c08e79989d331653d8b63156aca2f6e9e36d1173), name opencode), (digest (kind present, sha256 e79626f2dd6f94aa45d30f3fa63cd84319a6eefcd150b353cfaf274366926774), name pi), (digest (kind present, sha256 33a44002e9325102d5c6b62ded489d780fa5de598991538bc3c83187718ce48f), name node), (digest (kind present, sha256 9cbe75939fb45b04a83343ba53764ac87d18464c7c882053c7c446a3efe648bb), name direct_host_fixture), (digest (kind present, sha256 4932df1cef1fba0383afc1539730c2bee3b0e74e31812e154b7f4e4bbe04c6a1), name eval_runner), (digest (kind present, sha256 9fd36f87e4b90b07632b987a2e4ec81ca15a62c81bf983190cea6d715be2ad74), name bun), (digest (kind present, sha256 8dc77626dfb7f7858d26d4478de42dfc64b63731b71662e8cb5d92e6f385cfa4), name packages/opencode-plugin/dist/index-644n1d3v.js), (digest (kind present, sha256 73560763ea3e317d3c23f8813e612c35627599160e0802fb25d627df65c19b44), name packages/opencode-plugin/dist/index.js), (digest (kind present, sha256 40d1dc7b1c4fc0a4afde5e4d16b858ce7504460f1ae7fe43d08ed426b5aae1b3), name packages/opencode-plugin/dist/prompt-context-cnrxc43s.js), (digest (kind present, sha256 e0bb330afc8fd73d7f4f252d4905b0d85eb164a809c56976eb34f91c3f18f58a), name packages/opencode-plugin/dist/safe-notification-target-sy3stdmv.js), (digest (kind present, sha256 61ce0a267782d4b39ccc08c29080c0f644f2e5f2cce0999a73b24c155b9a62b9), name packages/pi-plugin/dist/index-3qw3p46r.js), (digest (kind present, sha256 08a56d2da8b8103fcdf1d9a04a9fd7922e3ff736acccb4dd8317dcaa7ef232ca), name packages/pi-plugin/dist/index-7nf3dp5z.js), (digest (kind present, sha256 b8b0b85b856bed47adb65596da36c8a32890f036891dbe4f54424173f981e10b), name packages/pi-plugin/dist/index.js), (digest (kind present, sha256 e1f4c0fff2d275f50d1d44182a070c4938a1df8a8a0c32c8c72e6e0827ede059), name packages/pi-plugin/dist/prompt-context-6kagc2j6.js), (digest (kind present, sha256 138d2e1fd9121b75f0e31c1a0b68447adf46604ff98554ac0a966dbaa303ec37), name packages/pi-plugin/dist/safe-notification-target-18czba43.js), (digest (kind present, sha256 82cc92e804f576b6f18f6ce26ab968ba54d534a2caaa586559301641a1553583), name packages/pi-plugin/dist/subagent-entry.js)
- harnesses: opencode 1.19.6, pi 1.10.0
- workflows: tide-gauge
- time: digest 8e0602e5d732d0caab7aa9a83345b00c0d6aa74bc1649f7cb2bb2d0b59cd6d92, value commit_date (aged 2026-03-04T05:06:07Z, fresh 2026-03-04T05:06:07Z), history_deadline_ms 120000, pace_ms 0, session_gap_ms 0, task_deadline_ms 120000
- permissions: digest 4fd43b49e12878f00fd11f0a96f20a1d0ff1f1f220c7a912010d48efca1676c9, value principal the user that runs the driver, sandbox off, tools (opencode (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), eidnara_off (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write), keyed (bash), (edit), (glob), (grep), (keyed_lookup), (keyed_search), (question), (read), (skill), (task), (todowrite), (webfetch), (write), none (bash), (edit), (glob), (grep), (question), (read), (skill), (task), (todowrite), (webfetch), (write)), pi (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), (read), (todowrite), (write), eidnara_off (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidnara_search), (read), (todowrite), (write), keyed (bash), (edit), (mcp__keyed__lookup), (mcp__keyed__search), (read), (write), none (bash), (edit), (read), (write))), workspace a directory of the arm's own, which holds the project's files
- evidence: digest 6b8440bf4e20b45fbaca9de8b448405ef85eeafdc7c4e1c8f9f1523b1039bd4b, value project (aged ba5209424ec327bfbc3736e2bfb73294cff0501fa371765a43ab14cf7a024ea7, fresh d11476abad15ceceaa82d99de147370803f55afbbc25f0bc728f5effb0cfb19e), workflow 44fe72027d83fdc8a14479e74dbbc4b8d42c2358c86edadee0cbc4d0965afaa0
- model: digest 94bf5eb958231ebfb972a7e041f67ea978b39c1af82af4db987c601f7b012770, value harness (identifier scripted.tide-gauge-v1, output_tokens 4096), product (identifier scripted.tide-gauge-v1)
- budget: context_window_tokens 180000, task_budgets (hard_deadline_ms 120000, max_model_calls 8, max_no_progress_iterations 3, max_tokens_in 200000, max_tokens_out 8192, max_tool_calls 8)

## What ran

- opencode, tide-gauge, fresh: run (none, keyed, eidnara, eidnara_off)
- opencode, tide-gauge, aged: run (none, keyed, eidnara, eidnara_off)
- pi, tide-gauge, fresh: run (none, keyed, eidnara, eidnara_off)
- pi, tide-gauge, aged: run (none, keyed, eidnara, eidnara_off)

## What each arm lived

An installation by the README alone answers every search from the stored rows, since it holds no admission record.

### opencode, fresh, none

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 81923 input tokens (an estimate from the requests' bytes), not priced

### opencode, fresh, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 84261 input tokens (an estimate from the requests' bytes), not priced

### opencode, fresh, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 4, aged project count 6
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 131412 input tokens (an estimate from the requests' bytes), not priced

### opencode, fresh, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 131119 input tokens (an estimate from the requests' bytes), not priced

### opencode, aged, none

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 163450 input tokens (an estimate from the requests' bytes), not priced

### opencode, aged, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 168126 input tokens (an estimate from the requests' bytes), not priced

### opencode, aged, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 4, aged project count 6
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 264352 input tokens (an estimate from the requests' bytes), not priced

### opencode, aged, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 261821 input tokens (an estimate from the requests' bytes), not priced

### pi, fresh, none

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 15345 input tokens (an estimate from the requests' bytes), not priced

### pi, fresh, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 17564 input tokens (an estimate from the requests' bytes), not priced

### pi, fresh, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 4, aged project count 6
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 47098 input tokens (an estimate from the requests' bytes), not priced

### pi, fresh, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 4 answered, 0 not answered
- scripted work turns: 6 calls, about 46384 input tokens (an estimate from the requests' bytes), not priced

### pi, aged, none

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 30378 input tokens (an estimate from the requests' bytes), not priced

### pi, aged, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 34811 input tokens (an estimate from the requests' bytes), not priced

### pi, aged, eidnara

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- stored memories: fresh project count 4, aged project count 6
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 98776 input tokens (an estimate from the requests' bytes), not priced

### pi, aged, eidnara_off

- ran without the sandbox: its arms could read each other's files
- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches
- tasks: 4 answered, 0 not answered
- scripted work turns: 12 calls, about 92441 input tokens (an estimate from the requests' bytes), not priced

## The scores

- each arm was lived once; this run does not measure how far two runs of one arm differ
- `upkeep_tokens`: the product's calls behind the turns of history stand in no figure of this report

**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under `product_calls` and `upkeep_tokens`, also for the tasks alone. Under `index_upkeep`, `store` is bytes on disk at the last task, and `processor_ms` is a running total of the daemon and not of the tasks. More is better for `correctness`, and less for every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced value reached the model. `eidnara_off` is Eidnara installed with its memory turned off: `eidnara_off` less `none` is what the installation adds, and `eidnara` less `eidnara_off` is what memory adds.

### opencode, fresh

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 4, tool_calls 0 | model_calls 8, tool_calls 4 | model_calls 4, tool_calls 0 | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 2/4 | 4/4 | 4/4 | 2/4 |
| duplicate_actions | 0 | 0 | 0 | 0 |
| index_upkeep | none | log (bytes 1922) | index (processor_ms 1280, product_calls 4, store (file 1683456, shm 65536, wal 5681544)) | index (processor_ms 1120, product_calls 0, store (file 897024, shm 65536, wal 3193064)) |
| latency | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 53), (bound point, censored 0, n 4, p 95, value 72) | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 108), (bound point, censored 0, n 4, p 95, value 145) | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 74), (bound point, censored 0, n 4, p 95, value 91) | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 72), (bound point, censored 0, n 4, p 95, value 93) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 2/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/1 | 0/1 | 0/1 | 0/1 |
| tokens | lower_bound false, tokens_in 54895, tokens_out 335 | lower_bound false, tokens_in 115700, tokens_out 943 | lower_bound false, tokens_in 88978, tokens_out 333 | lower_bound false, tokens_in 87699, tokens_out 335 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 21299, tokens_out 524 | lower_bound false, tokens_in 0, tokens_out 0 |

### opencode, aged

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 4, tool_calls 0 | model_calls 8, tool_calls 4 | model_calls 4, tool_calls 0 | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 2/4 | 4/4 | 4/4 | 2/4 |
| duplicate_actions | 0 | 0 | 0 | 0 |
| index_upkeep | none | log (bytes 3121) | index (processor_ms 1420, product_calls 4, store (file 1785856, shm 65536, wal 5380784)) | index (processor_ms 1150, product_calls 0, store (file 1789952, shm 65536, wal 4206584)) |
| latency | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 59), (bound point, censored 0, n 4, p 95, value 65) | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 106), (bound point, censored 0, n 4, p 95, value 134) | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 76), (bound point, censored 0, n 4, p 95, value 87) | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 76), (bound point, censored 0, n 4, p 95, value 99) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 2/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2 | 0/2 | 0/2 | 0/2 |
| tokens | lower_bound false, tokens_in 54892, tokens_out 335 | lower_bound false, tokens_in 116064, tokens_out 943 | lower_bound false, tokens_in 89358, tokens_out 333 | lower_bound false, tokens_in 87695, tokens_out 335 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 21914, tokens_out 524 | lower_bound false, tokens_in 0, tokens_out 0 |

### pi, fresh

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 4, tool_calls 0 | model_calls 8, tool_calls 4 | model_calls 4, tool_calls 0 | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 2/4 | 4/4 | 4/4 | 2/4 |
| duplicate_actions | 0 | 0 | 0 | 0 |
| index_upkeep | none | log (bytes 1702) | index (processor_ms 1290, product_calls 4, store (file 1683456, shm 65536, wal 5908144)) | index (processor_ms 1110, product_calls 0, store (file 897024, shm 65536, wal 3213664)) |
| latency | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 6), (bound point, censored 0, n 4, p 95, value 8) | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 11), (bound point, censored 0, n 4, p 95, value 23) | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 36), (bound point, censored 0, n 4, p 95, value 48) | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 22), (bound point, censored 0, n 4, p 95, value 27) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 2/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/1 | 0/1 | 0/1 | 0/1 |
| tokens | lower_bound false, tokens_in 10729, tokens_out 335 | lower_bound false, tokens_in 27380, tokens_out 952 | lower_bound false, tokens_in 34326, tokens_out 333 | lower_bound false, tokens_in 31447, tokens_out 335 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 20599, tokens_out 524 | lower_bound false, tokens_in 0, tokens_out 0 |

### pi, aged

| means | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| calls | model_calls 4, tool_calls 0 | model_calls 8, tool_calls 4 | model_calls 4, tool_calls 0 | model_calls 4, tool_calls 0 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0 |
| correctness | 2/4 | 4/4 | 4/4 | 2/4 |
| duplicate_actions | 0 | 0 | 0 | 0 |
| index_upkeep | none | log (bytes 2456) | index (processor_ms 1430, product_calls 4, store (file 1798144, shm 65536, wal 7086464)) | index (processor_ms 1150, product_calls 0, store (file 1789952, shm 65536, wal 4132424)) |
| latency | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 6), (bound point, censored 0, n 4, p 95, value 8) | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 11), (bound point, censored 0, n 4, p 95, value 23) | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 36), (bound point, censored 0, n 4, p 95, value 51) | censored 0, n 4, percentiles (bound point, censored 0, n 4, p 50, value 22), (bound point, censored 0, n 4, p 95, value 33) |
| lost | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 2/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 0/3, unseen_inputs 0 | 2/3, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/2 | 0/2 | 0/2 | 0/2 |
| tokens | lower_bound false, tokens_in 10729, tokens_out 335 | lower_bound false, tokens_in 27748, tokens_out 952 | lower_bound false, tokens_in 34967, tokens_out 333 | lower_bound false, tokens_in 31445, tokens_out 335 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 21214, tokens_out 524 | lower_bound false, tokens_in 0, tokens_out 0 |

### Fault cases

| case | evidence | runs | exercises | gap | closes |
| --- | --- | --- | --- | --- | --- |
| crossed-identities | crates/daemon/tests/portable_isolation/case1.rs::case1_two_users | gates | Two users bind one workspace, then a workspace each, then open sessions of one project on the daemon's route for plugins: the second looks for the first's note or rule. | - | - |
| crossed-identities | crates/daemon/tests/portable_isolation/case1.rs::case1_two_users#1.12 | gates | Two people's plugin routes carry one session id on one project root: behind the first's pass the second sends a pass and deletes the session, each is refused, and the first's session stands. | - | - |
| crossed-identities | crates/daemon/tests/portable_isolation/case6.rs::case6_identical_names | gates | Two organizations send one Bind, byte for byte, and write, find and read under one data root and under one each. | - | - |
| crossed-identities | crates/daemon/tests/portable_isolation/case6.rs::case6_identical_names#6.11 | gates | Two projects' plugin routes carry one session id: the second asks for the session's status, sends a pass and deletes the session. | - | - |
| crossed-identities | crates/portable-conformance/fixtures/denied.json | scripted+build | Asks with no binding, with another binding's handle, and for what its Bind did not name: each answers `denied`. | - | - |
| crossed-identities | crates/portable-conformance/fixtures/rebind-to-another-workspace.json | scripted+build | Closes a gateway and binds it to another workspace: a Find serves that one's memory and none of the first's. | - | - |
| access-revoked-during-retrieval | crates/daemon/tests/portable_isolation/case5.rs::case5_a_revoked_membership#5.2 | gates | Closes a member's gateway ahead of reading the answer to its Find: the Find is answered and the process exits 0. | - | - |
| access-revoked-during-retrieval | crates/daemon/tests/portable_isolation/case5.rs::case5_a_revoked_membership#5.1 | gates | Sends a member's gateway an `end` line with the handle of its binding: each later Find and Read is `denied`. | - | - |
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
| crashes | crates/daemon/src/source_capture_tests.rs::session_delete_retires_captured_sources_and_a_retry_recovers_a_stop_between_stores | gates | A `session.delete` is stopped between the Kernel's step and the Memory Store's by a returned error, and is sent again. | The stop is a returned error, behind which the hand-overs still run: no test ends a delete between its commit and its hand-overs, and the file that such a stop leaves stands behind the retry. | #2285 |
| cancellation | crates/portable-contract/tests/transport.rs::a_cancel_before_its_request_starts_holds_and_reaches_that_request_alone | gates | Cancels a Read ahead of its start: it is never written to the scripted peer, and the next Read is answered. | - | - |
| cancellation | crates/portable-contract/tests/transport.rs::an_answer_behind_a_cancel_is_dropped | gates | Cancels a Read that the scripted peer has taken: the wait ends at once, and the next Read gets its own answer, not the late one. | - | - |
| cancellation | crates/portable-contract/src/client.rs::a_request_cancelled_before_its_hand_off_hands_nothing_to_the_writer | gates | Cancels a Read ahead of its hand-off: the writer's queue stays empty, and the client reports no end. | - | - |
| cancellation | crates/portable-contract/src/client.rs::an_answer_decoded_behind_a_cancel_is_dropped | gates | Cancels a Read while the client decodes its answer: the answer is dropped. | - | - |
| cancellation | crates/daemon/tests/portable_gateway/scripted.rs::a_find_or_read_that_waited_past_its_deadline_and_the_grace_is_shed_with_no_call | gates | Holds the gateway until a Find and a Read are past their deadline and the grace: each is shed with no daemon call. | - | - |
| cancellation | packages/e2e-tests/tests/compare-scripted.test.ts::stops a turn at its deadline, records it as censored and keeps it in the latency count | gates | Holds the model's answer past the deadline of an OpenCode turn: the turn is stopped, and the session answers the next. | - | - |
| replay | packages/e2e-tests/tests/cassette-replay.test.ts::records a tool loop, replays it faithfully, and stops at the first miss | gates | Replays a recorded tool loop through OpenCode: the calls and texts are equal, and a request past the end is a miss. | - | - |
| replay | packages/e2e-tests/tests/cassette-replay.test.ts::refuses to persist a planted credential and writes no cassette | gates | Records a session whose prompt holds an invented credential: the recording is refused and no file is written. | - | - |
| replay | crates/daemon/tests/portable_isolation/case6.rs::case6_identical_names#6.3 | gates | Writes a note again, equal in name, text and writer: the first's key and revision answer, and nothing is written. | - | - |
| replay | crates/daemon/tests/portable_isolation/case1.rs::case1_two_users#1.7 | gates | Writes a note again from a later host session: the first's key and revision answer, and nothing is written. | - | - |
| disabled | crates/daemon/tests/portable_gateway/memory_off.rs::a_mapped_bind_serves_nothing_of_a_project_once_the_user_turns_the_product_off | gates | Turns the product off in the user's file: a new mapped Bind finds and reads nothing of the project it served before. | - | - |
| disabled | crates/daemon/tests/portable_gateway/memory_off.rs::with_memory_off_a_project_answers_the_bytes_of_one_that_holds_no_memory | gates | Turns memory off in the user's file: a project that holds memory answers the bytes of one that holds none. | - | - |
| disabled | packages/e2e-tests/tests/opencode-own-compaction.test.ts::with Eidnara disabled, OpenCode's requests behind its own compaction hold its summary | gates | Runs OpenCode's own compaction with the plugin disabled: each later request holds its summary and no fold. | - | - |
| disabled | packages/e2e-tests/tests/compare-scripted.test.ts::answers and calls the model with memory turned off as the harness alone does | gates | Runs OpenCode with the plugin and memory turned off in the user's file: its answers and calls are those without the plugin. | - | - |
| adapters-and-old-stores | packages/e2e-tests/tests/pi-smoke.test.ts::loads the built extension, completes one mock turn, and leaves no storage file | gates | Runs one Pi turn with the built extension: the request holds the history block and the three tools. | - | - |
| adapters-and-old-stores | packages/e2e-tests/tests/rust-smoke.test.ts::boots Rust mode and transforms a real session through HostModuleTransport | gates | Runs three OpenCode turns with the plugin: the daemon serves a transform of the session. | - | - |
| adapters-and-old-stores | crates/memory-store/tests/baseline.rs::this_build_opens_the_stores_that_earlier_builds_laid_down | gates | Compares the digest of this build's baseline with the one that the stores of six earlier builds hold. | The test opens no store that an earlier build wrote. | #2381 |
| adapters-and-old-stores | crates/daemon/tests/lifecycle_cli.rs::status_does_not_answer_healthy_for_a_daemon_that_refused_a_store_another_build_wrote | gates | Starts the daemon over a store of an earlier baseline: `status` fails, a Find is `unavailable`, the store is unchanged. | - | - |
| adapters-and-old-stores | crates/daemon/tests/portable_release_root.rs::a_root_of_the_pinned_build_is_served_by_this_build_and_opened_again_by_the_pinned_one | gates | Fills a root with release 1's build and kills this build's first daemon over it once its store is open: the second answers Find and Read as release 1 did, line for line, and Bind but for its handle and `host_records`; behind its stop, so does release 1 again. | - | - |
| adapters-and-old-stores | packages/e2e-tests/tests/standing-rules-older-store.test.ts::stands in the first request behind the update, and nobody said it again | none | Fills a store with an earlier release and opens a copy with this build: the request of the first prompt holds the user's rule. | `eval:compare` runs this file where it is given an earlier release; no job gives one, so no job runs it. | #2381 |

### Verdicts

- cost (eidnara_calls_beside_none met), quality (eidnara_not_stale_when_aged met, eidnara_right_when_aged met)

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

## Limits

- A capture read sees the asking project alone, so a missed value whose rule is stored under another root counts as lost at capture where its label enters there.
- The searches counted are those whose result a task's last request holds, and one that the fused route answered with nothing counts as not fused.
- A grade goes by the value as a whole word in the answer and by no act.
- The score `tokens` counts a token read from the provider's cache and one written to it alike, so a means that writes the cache more often can cost more at an equal score.
