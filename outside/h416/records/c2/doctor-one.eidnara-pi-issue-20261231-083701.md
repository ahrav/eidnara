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
- a file of 54 KB
- lines read from its end: 253
- 209 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- configuration, state admitted, enabled true: once, 2026-12-31 08:36, warnings 0 at most
- fold_authority, kind eidnara: once, 2026-12-31 08:36
- pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false: once, 2026-12-31 08:36, elapsed_ms 117 at most, daemon_ms 82 at most, messages 1 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false: once, 2026-12-31 08:36, elapsed_ms 27 at most, daemon_ms 18 at most, messages 3 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy: once, 2026-12-31 08:36, elapsed_ms 28 at most, daemon_ms 20 at most, messages 7 at most
- error, class HostCallError, code request_deadline: 4 times, 2026-12-31 08:36 to 2026-12-31 08:36
- pass, decision error, served_from raw, applied false: 4 times, 2026-12-31 08:36 to 2026-12-31 08:36, elapsed_ms 5008 at most, daemon_ms 0 at most, messages 27 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun true: 2 times, 2026-12-31 08:36 to 2026-12-31 08:36, elapsed_ms 34 at most, daemon_ms 25 at most, messages 29 at most
- pass, decision HARD, served_from transform, applied true, summary_begun true: 10 times, 2026-12-31 08:36 to 2026-12-31 08:36, elapsed_ms 64 at most, daemon_ms 57 at most, messages 37 at most
- connection_let_go, how release: once, 2026-12-31 08:36

The last 26 of these in their order:
- 2026-12-31 08:36: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:36: fold_authority, kind eidnara
- 2026-12-31 08:36, session 1: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 117, daemon_ms 82, messages 1
- 2026-12-31 08:36, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 27, daemon_ms 18, messages 3
- 2026-12-31 08:36, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 28, daemon_ms 19, messages 5
- 2026-12-31 08:36, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy, elapsed_ms 28, daemon_ms 20, messages 7
- 2026-12-31 08:36, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 31, daemon_ms 23, messages 9
- 2026-12-31 08:36, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 63, daemon_ms 56, messages 11
- 2026-12-31 08:36, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 64, daemon_ms 57, messages 13
- 2026-12-31 08:36, session 1: error, class HostCallError, code request_deadline
- 2026-12-31 08:36, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 5008, daemon_ms 0, messages 15
- 2026-12-31 08:36, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 38, daemon_ms 30, messages 17
- 2026-12-31 08:36, session 1: error, class HostCallError, code request_deadline
- 2026-12-31 08:36, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 5006, daemon_ms 0, messages 19
- 2026-12-31 08:36, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 41, daemon_ms 30, messages 21
- 2026-12-31 08:36, session 1: error, class HostCallError, code request_deadline
- 2026-12-31 08:36, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 5006, daemon_ms 0, messages 23
- 2026-12-31 08:36, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 44, daemon_ms 35, messages 25
- 2026-12-31 08:36, session 1: error, class HostCallError, code request_deadline
- 2026-12-31 08:36, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 5005, daemon_ms 0, messages 27
- 2026-12-31 08:36, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 34, daemon_ms 25, messages 29
- 2026-12-31 08:36, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 47, daemon_ms 39, messages 31
- 2026-12-31 08:36, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 36, daemon_ms 29, messages 33
- 2026-12-31 08:36, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 42, daemon_ms 35, messages 35
- 2026-12-31 08:36, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 36, daemon_ms 29, messages 37
- 2026-12-31 08:36: connection_let_go, how release

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
