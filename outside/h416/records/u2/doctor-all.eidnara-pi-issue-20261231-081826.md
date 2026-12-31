## Title
[pi] The agent lost the plan after a fold

## Description
Behind step twelve the agent no longer knew the first steps. I expected the summary to hold them.

## Environment
- Eidnara: 0.1.0
- Pi: 1.10.0
- OS: linux x64
- Node: 24.24.0

## User configuration
- `$schema` is set
- `enabled`: true
- `protected_tags`: 1
- `execute_threshold_percentage`: 40
- `history_budget_percentage`: 0.15
- `memory.enabled`: true
- `memory.auto_capture`: false
- `memory.auto_search.enabled`: false
- `memory.git_commit_indexing.enabled`: false
- `context_researcher.disable`: true
- `host.connection_file` is set
- `history_summarizer.model` is set

## Project configuration
- no file

## Pi
- settings.json exists: true
- settings.json reads: true
- a package of Eidnara that loads: true
- other packages: 1
- configuration files that were loaded: 1
- warnings of the configuration: 0
- list of sessions: ok

## Daemon
- storage: info
- model 1 of the summarizer: another provider, another model
- last failed summary: nothing to tell

## Log
- a file of 71 KB
- lines read from its end: 378
- 346 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy: once, 2026-12-31 08:18, elapsed_ms 27 at most, daemon_ms 19 at most, messages 7 at most
- configuration, state admitted, enabled true: 2 times, 2026-12-31 08:18 to 2026-12-31 08:18, warnings 0 at most
- fold_authority, kind eidnara: 2 times, 2026-12-31 08:18 to 2026-12-31 08:18
- pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false: 2 times, 2026-12-31 08:18 to 2026-12-31 08:18, elapsed_ms 117 at most, daemon_ms 82 at most, messages 1 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false: 2 times, 2026-12-31 08:18 to 2026-12-31 08:18, elapsed_ms 27 at most, daemon_ms 18 at most, messages 3 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun true: 2 times, 2026-12-31 08:18 to 2026-12-31 08:18, elapsed_ms 27 at most, daemon_ms 19 at most, messages 5 at most
- pass, decision HARD, served_from transform, applied true, summary_begun true: 19 times, 2026-12-31 08:18 to 2026-12-31 08:18, elapsed_ms 83 at most, daemon_ms 76 at most, messages 25 at most
- connection_let_go, how release: 2 times, 2026-12-31 08:18 to 2026-12-31 08:18

The last 32 of these in their order:
- 2026-12-31 08:18: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:18: fold_authority, kind eidnara
- 2026-12-31 08:18, session 1: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 117, daemon_ms 82, messages 1
- 2026-12-31 08:18, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 27, daemon_ms 18, messages 3
- 2026-12-31 08:18, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 27, daemon_ms 19, messages 5
- 2026-12-31 08:18, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy, elapsed_ms 27, daemon_ms 19, messages 7
- 2026-12-31 08:18, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 31, daemon_ms 22, messages 9
- 2026-12-31 08:18, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 63, daemon_ms 56, messages 11
- 2026-12-31 08:18, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 64, daemon_ms 56, messages 13
- 2026-12-31 08:18, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 74, daemon_ms 67, messages 15
- 2026-12-31 08:18, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 73, daemon_ms 66, messages 17
- 2026-12-31 08:18, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 76, daemon_ms 69, messages 19
- 2026-12-31 08:18, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 74, daemon_ms 67, messages 21
- 2026-12-31 08:18, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 83, daemon_ms 76, messages 23
- 2026-12-31 08:18, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 75, daemon_ms 69, messages 25
- 2026-12-31 08:18: connection_let_go, how release
- 2026-12-31 08:18: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:18: fold_authority, kind eidnara
- 2026-12-31 08:18, session 2: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 53, daemon_ms 16, messages 1
- 2026-12-31 08:18, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 27, daemon_ms 16, messages 3
- 2026-12-31 08:18, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 27, daemon_ms 18, messages 5
- 2026-12-31 08:18, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 45, daemon_ms 38, messages 7
- 2026-12-31 08:18, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 53, daemon_ms 46, messages 9
- 2026-12-31 08:18, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 63, daemon_ms 56, messages 11
- 2026-12-31 08:18, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 63, daemon_ms 56, messages 13
- 2026-12-31 08:18, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 64, daemon_ms 57, messages 15
- 2026-12-31 08:18, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 65, daemon_ms 58, messages 17
- 2026-12-31 08:18, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 76, daemon_ms 69, messages 19
- 2026-12-31 08:18, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 72, daemon_ms 64, messages 21
- 2026-12-31 08:18, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 73, daemon_ms 66, messages 23
- 2026-12-31 08:18, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 77, daemon_ms 70, messages 25
- 2026-12-31 08:18: connection_let_go, how release

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
