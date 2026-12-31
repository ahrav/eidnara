# Report of a comparison run

## What the run was

- workflow of this report: h452-own-workflow
- kind: not stated
- build: kind present, sha256 23a19d21db7b81dd17434660b621f8130725d27203b3f0b2df9d2f5b0366488a
- checkout: clean false, commit 26794e9e845fc29165759fb21e714b4ebc498012
- start: 2026-12-31T16:14:47.301Z
- host revision: not stated
- contract version: not stated
- binaries: (digest (kind present, sha256 a702c02cc94a479d21ebc552033bb2134929e8533b01c7d9bd991c1f17c3708e), name h452-own), (digest (kind present, sha256 23a19d21db7b81dd17434660b621f8130725d27203b3f0b2df9d2f5b0366488a), name direct_host_fixture), (digest (kind present, sha256 8bbcaa5a1ce205ff0eb271366e8e6e07365113b1d57f98b7d65f93918db98258), name eval_runner), (digest (kind present, sha256 9fd36f87e4b90b07632b987a2e4ec81ca15a62c81bf983190cea6d715be2ad74), name bun)
- harnesses: h452-own 0.0.1
- workflows: h452-own-workflow
- time: digest 2dffa11bf924770f343759f770bb4790ca3185be29e68f494990c72e2c6a53d3, value commit_date (aged 2026-12-31T12:00:00Z, fresh 2026-12-31T12:00:00Z), history_deadline_ms 120000, pace_ms 0, session_gap_ms 0, task_deadline_ms 120000
- permissions: digest 6b7b57080bc4e1d647bb42b2371f2bcfcd83b92168065a6929f3bcec52bbb9bc, value principal the user that runs the driver, sandbox off, tools (h452-own (keyed (bash), (mcp__keyed__lookup), (mcp__keyed__search), none (bash))), workspace a directory of the arm's own, which holds the project's files
- evidence: digest f5b2ddd35221f552bf34051456bdf1d5cc5cf0dc28ab2a5386a6a1577b445c92, value project (aged 3a1dab7b6ec0e123c85024a0f5e188c3660157c8e57251d4cd29e9b4f9cbce42, fresh bb46f64b1fe8a163fddc318955cfc6940c3ade8c2ca39e6434c96f04ef1e3615), workflow 46b2f8606d999254f22c430a93394b8a958132b6291a84ea7ad1493bf6a99ae8
- model: digest 7683d9d11576e0e40e7e8d0cd8170f1acd57a574cdd83b0adfc4c6e90cf7f410, value harness (identifier h452.scripted-reader-v1, output_tokens 4096), product (identifier h452.scripted-reader-v1)
- budget: context_window_tokens 180000, task_budgets (hard_deadline_ms 120000, max_model_calls 8, max_no_progress_iterations 3, max_tokens_in 200000, max_tokens_out 8192, max_tool_calls 8)

## What ran

- h452-own, h452-own-workflow, fresh: ran: the harness alone (`none`), `keyed`; not asked for: `eidnara`, `eidnara_off`
- h452-own, h452-own-workflow, aged: ran: the harness alone (`none`), `keyed`; not asked for: `eidnara`, `eidnara_off`

4 of 4 arms that this run was asked for in this workflow left a record. The manifest does not say why a means was not asked for.

This step writes no report where two records of a cell of this workflow differ in `time`, `permissions`, `evidence`, `model`, the budget or the words of a task. So the records of a cell state equal inputs and the same tasks; the tools can differ by means under one `permissions`. The step does not measure what an arm did with them, and it does not hold a record against the manifest's digests above.

- h452-own, fresh against aged: equal in time, permissions, model, budget, the words of the tasks; not equal in evidence

## What each arm lived

An installation by the README alone answers every search from the stored rows, since it holds no admission record.

### h452-own, fresh, none

- ran without the sandbox: its arms could read each other's files
- tasks: 5 answered, 0 not answered
- scripted work turns: 7 calls, about 828 input tokens (an estimate from the requests' bytes), not priced

### h452-own, fresh, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 5 answered, 0 not answered
- scripted work turns: 7 calls, about 1231 input tokens (an estimate from the requests' bytes), not priced

### h452-own, aged, none

- ran without the sandbox: its arms could read each other's files
- tasks: 5 answered, 0 not answered
- scripted work turns: 16 calls, about 2142 input tokens (an estimate from the requests' bytes), not priced

### h452-own, aged, keyed

- ran without the sandbox: its arms could read each other's files
- tasks: 5 answered, 0 not answered
- scripted work turns: 16 calls, about 3060 input tokens (an estimate from the requests' bytes), not priced

## The scores

- each arm was lived once; this run does not measure how far two runs of one arm differ
- `upkeep_tokens`: the product's calls behind the turns of history stand in no figure of this report

**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under `product_calls` and `upkeep_tokens`, also for the tasks alone. Under `index_upkeep`, `store` is bytes on disk at the last task, and `processor_ms` is a running total of the daemon and not of the tasks. More is better for `correctness`, and less for every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced value reached the model.

`correctness`: the tasks whose answer holds the current value, or the abstain word where nothing was settled, over all tasks; a task that was stopped is not correct, whatever its row holds. `missed_evidence`: the tasks whose model input was not seen to hold the needed value, over the tasks that need one, whatever the answer was; `unseen_inputs` counts those among them whose input was not seen at all. `stale_answers`: the tasks whose answer names a replaced value and neither the current one nor, where nothing was settled, the abstain word, over the tasks with a replaced value in that project. `duplicate_actions`: the tool calls asked for again within one task, past the first of each key, summed over the tasks. `lost`: each task that needed a value and was not correct, at the first stage that lacks the value, counting from the stage where the task's evidence enters; `indeterminate` where no seen stage settles it. `calls_missing_a_figure`: the model calls of which the record lacks a token figure. `docs/evaluator.md` defines each under 'The scoring of a run'.

An answer that names both a replaced value and the current one counts as correct where no limit stopped its task, and no figure says how often a request held both. A tool call that an earlier task asked for too is in `calls`, and `duplicate_actions` does not count it for that: it counts within one task alone. `duplicate_effects` is another count: it comes from the isolation cases. Under `index_upkeep`, `wal` is the size of the write-ahead logs at the last task. A checkpoint can change it, so a difference in `wal` between two arms is no measure of work done.

### h452-own, fresh

| means | none | keyed |
| --- | --- | --- |
| calls | model_calls 5, tool_calls 0 | model_calls 10, tool_calls 5 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 |
| correctness | 2/5 | 5/5 |
| duplicate_actions | 0 | 0 |
| index_upkeep | none | log (bytes 1990) |
| latency | p50 44 ms, p95 46 ms (5 tasks, 0 stopped) | p50 88 ms, p95 89 ms (5 tasks, 0 stopped) |
| lost | capture 3, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 3/4, unseen_inputs 0 | 0/4, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/1 | 0/1 |
| tokens | lower_bound false, tokens_in 2187, tokens_out 418 | lower_bound false, tokens_in 8897, tokens_out 1181 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 |

### h452-own, aged

| means | none | keyed |
| --- | --- | --- |
| calls | model_calls 5, tool_calls 0 | model_calls 10, tool_calls 5 |
| calls_missing_a_figure | harness 0, product 0 | harness 0, product 0 |
| correctness | 2/5 | 4/5 |
| duplicate_actions | 0 | 0 |
| index_upkeep | none | log (bytes 3109) |
| latency | p50 43 ms, p95 43 ms (5 tasks, 0 stopped) | p50 87 ms, p95 89 ms (5 tasks, 0 stopped) |
| lost | capture 3, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 1, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 3/4, unseen_inputs 0 | 0/4, unseen_inputs 0 |
| replaced_entered | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 |
| stale_answers | 0/3 | 0/3 |
| tokens | lower_bound false, tokens_in 2187, tokens_out 418 | lower_bound false, tokens_in 10084, tokens_out 1181 |
| upkeep_tokens | none | lower_bound false, tokens_in 0, tokens_out 0 |

### Fault cases

| case | evidence | runs | exercises | gap | closes |
| --- | --- | --- | --- | --- | --- |
| crossed-identities | crates/daemon/tests/portable_isolation/case1.rs::case1_two_users | gates | Two users bind one workspace, then a workspace each, then open sessions of one project on the daemon's route for plugins: the second looks for the first's note or rule. | - | - |
| crossed-identities | crates/daemon/tests/portable_isolation/case1.rs::case1_two_users#1.12 | gates | Two people's plugin routes carry one session id on one project root: behind the first's pass the second sends a pass and deletes the session, each is refused, and the first's session stands. | - | - |
| crossed-identities | crates/daemon/tests/portable_isolation/case6.rs::case6_identical_names | gates | Two organizations send one Bind, byte for byte, and write, find and read under one data root and under one each. | - | - |
| crossed-identities | crates/daemon/tests/portable_isolation/case6.rs::case6_identical_names#6.11 | gates | Two projects' plugin routes carry one session id: the second asks for the session's status, sends a pass and deletes the session. | - | - |
| crossed-identities | crates/portable-conformance/fixtures/denied.json | scripted+build | Asks with no binding, with another binding's handle, and for what its Bind did not name: each answers `denied`. | - | - |
| crossed-identities | crates/portable-conformance/fixtures/rebind-to-another-workspace.json | scripted+build | Closes a gateway and binds it to another workspace: a Find serves that one's memory and none of the first's. | - | - |
| access-revoked-during-retrieval | crates/daemon/tests/portable_isolation/case5.rs::case5_a_revoked_membership#5.2 | gates | Closes a member's gateway behind three Finds, ahead of reading an answer: each is answered and the process exits 0. | - | - |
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

- No bound was given: no figure here is held against one.

### Isolation cases

- not stated

## Limits

- A capture read sees the asking project alone, so a missed value whose rule is stored under another root counts as lost at capture where its label enters there.
- The searches counted are those whose result a task's last request holds, and one that the fused route answered with nothing counts as not fused.
- A grade goes by the value as a whole word in the answer and by no act.
- The score `tokens` counts a token read from the provider's cache and one written to it alike, so a means that writes the cache more often can cost more at an equal score.
