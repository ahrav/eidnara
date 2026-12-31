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
- last failed summary: left out, since it can be of another session

## Log
- a file of 95 KB
- lines read from its end: 527
- 249 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- configuration, state admitted, enabled true: once, 2026-12-31 08:23, warnings 0 at most
- fold_authority, kind native: once, 2026-12-31 08:23
- pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false: 2 times, 2026-12-31 08:23 to 2026-12-31 08:23, elapsed_ms 193 at most, daemon_ms 103 at most, messages 5 at most
- pass, decision HARD, served_from transform, applied true, summary_begun true: 11 times, 2026-12-31 08:23 to 2026-12-31 08:23, elapsed_ms 110 at most, daemon_ms 100 at most, messages 5 at most

The last 15 of these in their order:
- 2026-12-31 08:23: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:23: fold_authority, kind native
- 2026-12-31 08:23, session 1: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 193, daemon_ms 103, messages 3
- 2026-12-31 08:23, session 1: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 35, daemon_ms 19, messages 5
- 2026-12-31 08:23, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 88, daemon_ms 81, messages 5
- 2026-12-31 08:23, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 85, daemon_ms 77, messages 5
- 2026-12-31 08:23, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 92, daemon_ms 85, messages 5
- 2026-12-31 08:23, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 110, daemon_ms 93, messages 5
- 2026-12-31 08:23, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 96, daemon_ms 89, messages 5
- 2026-12-31 08:23, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 101, daemon_ms 95, messages 5
- 2026-12-31 08:23, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 103, daemon_ms 96, messages 5
- 2026-12-31 08:23, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 105, daemon_ms 100, messages 5
- 2026-12-31 08:23, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 102, daemon_ms 96, messages 5
- 2026-12-31 08:23, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 100, daemon_ms 94, messages 5
- 2026-12-31 08:23, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 102, daemon_ms 96, messages 5

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
