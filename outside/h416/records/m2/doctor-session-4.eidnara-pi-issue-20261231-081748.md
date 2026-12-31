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
- other packages: 0
- configuration files that were loaded: 1
- warnings of the configuration: 0
- list of sessions: ok

## Daemon
- storage: info
- model 1 of the summarizer: another provider, another model
- last failed summary: left out, since it can be of another session

## Log
- a file of 293 KB
- lines read from its end: 1516
- 147 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false: once, 2026-12-31 08:17, elapsed_ms 50 at most, daemon_ms 16 at most, messages 1 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false: once, 2026-12-31 08:17, elapsed_ms 26 at most, daemon_ms 17 at most, messages 3 at most
- error, class Error, code other: 2 times, 2026-12-31 08:17 to 2026-12-31 08:17
- pass, decision error, served_from raw, applied false: 2 times, 2026-12-31 08:17 to 2026-12-31 08:17, elapsed_ms 7 at most, daemon_ms 0 at most, messages 19 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun true: 2 times, 2026-12-31 08:17 to 2026-12-31 08:17, elapsed_ms 119 at most, daemon_ms 100 at most, messages 21 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy: once, 2026-12-31 08:17, elapsed_ms 39 at most, daemon_ms 31 at most, messages 23 at most
- pass, decision HARD, served_from transform, applied true, summary_begun true: 6 times, 2026-12-31 08:17 to 2026-12-31 08:17, elapsed_ms 67 at most, daemon_ms 60 at most, messages 25 at most
- configuration, state admitted, enabled true: 6 times, 2026-12-31 08:16 to 2026-12-31 08:17, warnings 0 at most
- fold_authority, kind eidnara: 6 times, 2026-12-31 08:16 to 2026-12-31 08:17
- start_refused, reason wedged: once, 2026-12-31 08:17
- connection_let_go, how release: 7 times, 2026-12-31 08:16 to 2026-12-31 08:17

The last 35 of these in their order:
- 2026-12-31 08:16: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:16: fold_authority, kind eidnara
- 2026-12-31 08:16: connection_let_go, how release
- 2026-12-31 08:16: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:16: fold_authority, kind eidnara
- 2026-12-31 08:17: connection_let_go, how release
- 2026-12-31 08:17: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:17: fold_authority, kind eidnara
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 50, daemon_ms 16, messages 1
- 2026-12-31 08:17, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 26, daemon_ms 17, messages 3
- 2026-12-31 08:17, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 30, daemon_ms 21, messages 5
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 44, daemon_ms 36, messages 7
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 51, daemon_ms 43, messages 9
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 60, daemon_ms 53, messages 11
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 64, daemon_ms 57, messages 13
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 67, daemon_ms 60, messages 15
- 2026-12-31 08:17: connection_let_go, how release
- 2026-12-31 08:17, session 1: error, class Error, code other
- 2026-12-31 08:17, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 7, daemon_ms 0, messages 17
- 2026-12-31 08:17, session 1: error, class Error, code other
- 2026-12-31 08:17, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 7, daemon_ms 0, messages 19
- 2026-12-31 08:17, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 119, daemon_ms 100, messages 21
- 2026-12-31 08:17, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy, elapsed_ms 39, daemon_ms 31, messages 23
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 48, daemon_ms 41, messages 25
- 2026-12-31 08:17: connection_let_go, how release
- 2026-12-31 08:17: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:17: fold_authority, kind eidnara
- 2026-12-31 08:17: connection_let_go, how release
- 2026-12-31 08:17: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:17: fold_authority, kind eidnara
- 2026-12-31 08:17: connection_let_go, how release
- 2026-12-31 08:17: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:17: fold_authority, kind eidnara
- 2026-12-31 08:17: start_refused, reason wedged
- 2026-12-31 08:17: connection_let_go, how release

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
