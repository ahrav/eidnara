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
- last failed summary: nothing to tell

## Log
- a file of 81 KB
- lines read from its end: 395
- 348 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- configuration, state admitted, enabled true: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06, warnings 0 at most
- fold_authority, kind eidnara: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06
- pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06, elapsed_ms 116 at most, daemon_ms 81 at most, messages 1 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06, elapsed_ms 27 at most, daemon_ms 17 at most, messages 3 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun true: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06, elapsed_ms 27 at most, daemon_ms 19 at most, messages 5 at most
- pass, decision HARD, served_from transform, applied true, summary_begun true: 15 times, 2026-12-31 09:06 to 2026-12-31 09:06, elapsed_ms 70 at most, daemon_ms 63 at most, messages 25 at most
- pass, decision error, served_from raw, applied false: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06, elapsed_ms 7 at most, daemon_ms 0 at most, messages 19 at most
- capture, event pending, class Error, code other: 4 times, 2026-12-31 09:06 to 2026-12-31 09:06
- error, class Error, code other: 10 times, 2026-12-31 09:06 to 2026-12-31 09:06
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary recovering: once, 2026-12-31 09:06, elapsed_ms 105 at most, daemon_ms 86 at most, messages 21 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06, elapsed_ms 41 at most, daemon_ms 32 at most, messages 25 at most
- connection_let_go, how release: 3 times, 2026-12-31 09:06 to 2026-12-31 09:06

The last 40 of these in their order:
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 47, daemon_ms 40, messages 11
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 69, daemon_ms 61, messages 13
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 64, daemon_ms 56, messages 15
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 66, daemon_ms 58, messages 17
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 66, daemon_ms 58, messages 19
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 66, daemon_ms 59, messages 21
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 70, daemon_ms 63, messages 23
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 65, daemon_ms 58, messages 25
- 2026-12-31 09:06: connection_let_go, how release
- 2026-12-31 09:06: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 09:06: fold_authority, kind eidnara
- 2026-12-31 09:06, session 2: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 50, daemon_ms 17, messages 1
- 2026-12-31 09:06, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 26, daemon_ms 16, messages 3
- 2026-12-31 09:06, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 24, daemon_ms 16, messages 5
- 2026-12-31 09:06, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 41, daemon_ms 34, messages 7
- 2026-12-31 09:06, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 52, daemon_ms 45, messages 9
- 2026-12-31 09:06, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 44, daemon_ms 37, messages 11
- 2026-12-31 09:06, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 56, daemon_ms 48, messages 13
- 2026-12-31 09:06, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 58, daemon_ms 50, messages 15
- 2026-12-31 09:06: connection_let_go, how release
- 2026-12-31 09:06, session 2: error, class Error, code other
- 2026-12-31 09:06, session 2: pass, decision error, served_from raw, applied false, elapsed_ms 7, daemon_ms 0, messages 17
- 2026-12-31 09:06, session 2: error, class Error, code other
- 2026-12-31 09:06, session 2: error, class Error, code other
- 2026-12-31 09:06, session 2: capture, event pending, class Error, code other
- 2026-12-31 09:06, session 2: error, class Error, code other
- 2026-12-31 09:06, session 2: capture, event pending, class Error, code other
- 2026-12-31 09:06, session 2: error, class Error, code other
- 2026-12-31 09:06, session 2: error, class Error, code other
- 2026-12-31 09:06, session 2: error, class Error, code other
- 2026-12-31 09:06, session 2: pass, decision error, served_from raw, applied false, elapsed_ms 5, daemon_ms 0, messages 19
- 2026-12-31 09:06, session 2: error, class Error, code other
- 2026-12-31 09:06, session 2: capture, event pending, class Error, code other
- 2026-12-31 09:06, session 2: error, class Error, code other
- 2026-12-31 09:06, session 2: capture, event pending, class Error, code other
- 2026-12-31 09:06, session 2: error, class Error, code other
- 2026-12-31 09:06, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary recovering, elapsed_ms 105, daemon_ms 86, messages 21
- 2026-12-31 09:06, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff, elapsed_ms 41, daemon_ms 32, messages 23
- 2026-12-31 09:06, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff, elapsed_ms 31, daemon_ms 23, messages 25
- 2026-12-31 09:06: connection_let_go, how release

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
