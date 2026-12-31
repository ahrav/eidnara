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
- a file of 79 KB
- lines read from its end: 384
- 161 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- configuration, state admitted, enabled true: 2 times, 2026-12-31 08:40 to 2026-12-31 08:40, warnings 0 at most
- fold_authority, kind eidnara: 2 times, 2026-12-31 08:40 to 2026-12-31 08:40
- pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false: once, 2026-12-31 08:40, elapsed_ms 53 at most, daemon_ms 18 at most, messages 1 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false: once, 2026-12-31 08:40, elapsed_ms 27 at most, daemon_ms 18 at most, messages 3 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy: once, 2026-12-31 08:40, elapsed_ms 26 at most, daemon_ms 18 at most, messages 7 at most
- pass, decision HARD, served_from transform, applied true, summary_begun true: 6 times, 2026-12-31 08:40 to 2026-12-31 08:40, elapsed_ms 68 at most, daemon_ms 61 at most, messages 25 at most
- error, class HostCallError, code request_deadline, kind outcome_unknown: 4 times, 2026-12-31 08:40 to 2026-12-31 08:41
- pass, decision error, served_from raw, applied false: 4 times, 2026-12-31 08:40 to 2026-12-31 08:41, elapsed_ms 5009 at most, daemon_ms 0 at most, messages 27 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun true: 2 times, 2026-12-31 08:40 to 2026-12-31 08:41, elapsed_ms 33 at most, daemon_ms 24 at most, messages 29 at most
- connection_let_go, how release: 3 times, 2026-12-31 08:40 to 2026-12-31 08:41

The last 26 of these in their order:
- 2026-12-31 08:40: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:40: fold_authority, kind eidnara
- 2026-12-31 08:40: connection_let_go, how release
- 2026-12-31 08:40: connection_let_go, how release
- 2026-12-31 08:40: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:40: fold_authority, kind eidnara
- 2026-12-31 08:40, session 1: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 53, daemon_ms 18, messages 1
- 2026-12-31 08:40, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 27, daemon_ms 18, messages 3
- 2026-12-31 08:40, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 27, daemon_ms 19, messages 5
- 2026-12-31 08:40, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy, elapsed_ms 26, daemon_ms 18, messages 7
- 2026-12-31 08:40, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 40, daemon_ms 31, messages 9
- 2026-12-31 08:40, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 61, daemon_ms 54, messages 11
- 2026-12-31 08:40, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 68, daemon_ms 61, messages 13
- 2026-12-31 08:40, session 1: error, class HostCallError, code request_deadline, kind outcome_unknown
- 2026-12-31 08:40, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 5009, daemon_ms 0, messages 15
- 2026-12-31 08:40, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 35, daemon_ms 27, messages 17
- 2026-12-31 08:40, session 1: error, class HostCallError, code request_deadline, kind outcome_unknown
- 2026-12-31 08:40, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 5006, daemon_ms 0, messages 19
- 2026-12-31 08:40, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 37, daemon_ms 27, messages 21
- 2026-12-31 08:40, session 1: error, class HostCallError, code request_deadline, kind outcome_unknown
- 2026-12-31 08:40, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 5005, daemon_ms 0, messages 23
- 2026-12-31 08:40, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 38, daemon_ms 29, messages 25
- 2026-12-31 08:41, session 1: error, class HostCallError, code request_deadline, kind outcome_unknown
- 2026-12-31 08:41, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 5005, daemon_ms 0, messages 27
- 2026-12-31 08:41, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 33, daemon_ms 24, messages 29
- 2026-12-31 08:41: connection_let_go, how release

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
