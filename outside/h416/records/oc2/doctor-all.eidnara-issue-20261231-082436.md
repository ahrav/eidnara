## Title
The agent lost the plan after a fold

## Description
Behind step twelve the agent no longer knew the first steps. I expected the summary to hold them.

## Environment
- Eidnara: 0.1.0
- OpenCode: 1.19.6 [cli]
- OS: linux x64
- Node: 24.24.0

## User configuration
- `$schema` is set
- `execute_threshold_percentage`: 40
- `history_budget_percentage`: 0.15
- `context_researcher.disable`: true
- `memory.auto_capture`: false
- `host.connection_file` is set

## Project configuration
- no file

## OpenCode
- installations found: 1
- plugin registered in a configuration that OpenCode loads: true
- plugin registered in the user's opencode.json: true
- plugin registered in the user's tui.json: false
- plugin registered in the project's opencode.json: false
- the user's opencode.json reads: true
- the user's tui.json reads: true
- files of the project's opencode.json that do not read: 0
- Eidnara enabled: true
- fold authority: native
- OpenCode's own compaction: auto false, prune false
- conflicts looked for: true
- conflict: noFoldAuthority
- list of sessions: ok

## Daemon
- storage: info
- models of the summarizer: none is configured
- last failed summary: nothing to tell

## Log
- a file of 95 KB
- lines read from its end: 527
- 498 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- configuration, state admitted, enabled true: once, 2026-12-31 08:24, warnings 0 at most
- fold_authority, kind native: once, 2026-12-31 08:24
- pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false: 4 times, 2026-12-31 08:24 to 2026-12-31 08:24, elapsed_ms 192 at most, daemon_ms 102 at most, messages 5 at most
- error, class HostCallError, code request_deadline: once, 2026-12-31 08:24
- pass, decision error, served_from raw, applied false: once, 2026-12-31 08:24, elapsed_ms 5004 at most, daemon_ms 0 at most, messages 19 at most
- pass, decision HARD, served_from transform, applied true, summary_begun true: 21 times, 2026-12-31 08:24 to 2026-12-31 08:24, elapsed_ms 109 at most, daemon_ms 100 at most, messages 7 at most

The last 29 of these in their order:
- 2026-12-31 08:24: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:24: fold_authority, kind native
- 2026-12-31 08:24, session 1: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 192, daemon_ms 102, messages 3
- 2026-12-31 08:24, session 1: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 25, daemon_ms 19, messages 5
- 2026-12-31 08:24, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 98, daemon_ms 81, messages 5
- 2026-12-31 08:24, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 85, daemon_ms 79, messages 5
- 2026-12-31 08:24, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 101, daemon_ms 85, messages 5
- 2026-12-31 08:24, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 101, daemon_ms 96, messages 5
- 2026-12-31 08:24, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 95, daemon_ms 89, messages 5
- 2026-12-31 08:24, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 96, daemon_ms 90, messages 5
- 2026-12-31 08:24, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 100, daemon_ms 94, messages 5
- 2026-12-31 08:24, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 105, daemon_ms 100, messages 5
- 2026-12-31 08:24, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 101, daemon_ms 96, messages 5
- 2026-12-31 08:24, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 103, daemon_ms 97, messages 5
- 2026-12-31 08:24, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 102, daemon_ms 96, messages 5
- 2026-12-31 08:24, session 2: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 31, daemon_ms 15, messages 3
- 2026-12-31 08:24, session 2: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 22, daemon_ms 18, messages 5
- 2026-12-31 08:24, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 77, daemon_ms 72, messages 5
- 2026-12-31 08:24, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 79, daemon_ms 74, messages 5
- 2026-12-31 08:24, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 85, daemon_ms 79, messages 5
- 2026-12-31 08:24, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 90, daemon_ms 85, messages 5
- 2026-12-31 08:24, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 98, daemon_ms 92, messages 5
- 2026-12-31 08:24, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 92, daemon_ms 86, messages 5
- 2026-12-31 08:24, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 106, daemon_ms 90, messages 5
- 2026-12-31 08:24, session 2: error, class HostCallError, code request_deadline
- 2026-12-31 08:24, session 2: pass, decision error, served_from raw, applied false, elapsed_ms 5004, daemon_ms 0, messages 19
- 2026-12-31 08:24, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 102, daemon_ms 94, messages 7
- 2026-12-31 08:24, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 105, daemon_ms 99, messages 7
- 2026-12-31 08:24, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 109, daemon_ms 92, messages 7

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
