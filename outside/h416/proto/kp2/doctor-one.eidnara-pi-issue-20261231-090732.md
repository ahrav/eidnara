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
- last failed summary: left out, since it can be of another session

## Log
- a file of 81 KB
- lines read from its end: 394
- 155 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- configuration, state admitted, enabled true: 2 times, 2026-12-31 09:07 to 2026-12-31 09:07, warnings 0 at most
- fold_authority, kind eidnara: 2 times, 2026-12-31 09:07 to 2026-12-31 09:07
- pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false: once, 2026-12-31 09:07, elapsed_ms 56 at most, daemon_ms 16 at most, messages 1 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false: once, 2026-12-31 09:07, elapsed_ms 28 at most, daemon_ms 17 at most, messages 3 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun true: once, 2026-12-31 09:07, elapsed_ms 27 at most, daemon_ms 17 at most, messages 5 at most
- pass, decision HARD, served_from transform, applied true, summary_begun true: 5 times, 2026-12-31 09:07 to 2026-12-31 09:07, elapsed_ms 61 at most, daemon_ms 54 at most, messages 15 at most
- error, class Error, code GenericFailure: 3 times, 2026-12-31 09:07 to 2026-12-31 09:07
- capture, event pending, class Error, code GenericFailure: once, 2026-12-31 09:07
- pass, decision error, served_from raw, applied false: 2 times, 2026-12-31 09:07 to 2026-12-31 09:07, elapsed_ms 7 at most, daemon_ms 0 at most, messages 19 at most
- capture, event pending, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF: 3 times, 2026-12-31 09:07 to 2026-12-31 09:07
- error, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF: 7 times, 2026-12-31 09:07 to 2026-12-31 09:07
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary recovering: once, 2026-12-31 09:07, elapsed_ms 104 at most, daemon_ms 85 at most, messages 21 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff: 2 times, 2026-12-31 09:07 to 2026-12-31 09:07, elapsed_ms 40 at most, daemon_ms 32 at most, messages 25 at most
- connection_let_go, how release: 3 times, 2026-12-31 09:07 to 2026-12-31 09:07

The last 34 of these in their order:
- 2026-12-31 09:07: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 09:07: fold_authority, kind eidnara
- 2026-12-31 09:07: connection_let_go, how release
- 2026-12-31 09:07: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 09:07: fold_authority, kind eidnara
- 2026-12-31 09:07, session 1: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 56, daemon_ms 16, messages 1
- 2026-12-31 09:07, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 28, daemon_ms 17, messages 3
- 2026-12-31 09:07, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 27, daemon_ms 17, messages 5
- 2026-12-31 09:07, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 39, daemon_ms 32, messages 7
- 2026-12-31 09:07, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 49, daemon_ms 41, messages 9
- 2026-12-31 09:07, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 59, daemon_ms 51, messages 11
- 2026-12-31 09:07, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 60, daemon_ms 52, messages 13
- 2026-12-31 09:07, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 61, daemon_ms 54, messages 15
- 2026-12-31 09:07: connection_let_go, how release
- 2026-12-31 09:07, session 1: error, class Error, code GenericFailure
- 2026-12-31 09:07, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 7, daemon_ms 0, messages 17
- 2026-12-31 09:07, session 1: error, class Error, code GenericFailure
- 2026-12-31 09:07, session 1: error, class Error, code GenericFailure
- 2026-12-31 09:07, session 1: capture, event pending, class Error, code GenericFailure
- 2026-12-31 09:07, session 1: error, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF
- 2026-12-31 09:07, session 1: capture, event pending, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF
- 2026-12-31 09:07, session 1: error, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF
- 2026-12-31 09:07, session 1: error, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF
- 2026-12-31 09:07, session 1: error, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF
- 2026-12-31 09:07, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 5, daemon_ms 0, messages 19
- 2026-12-31 09:07, session 1: error, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF
- 2026-12-31 09:07, session 1: capture, event pending, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF
- 2026-12-31 09:07, session 1: error, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF
- 2026-12-31 09:07, session 1: capture, event pending, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF
- 2026-12-31 09:07, session 1: error, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF
- 2026-12-31 09:07, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary recovering, elapsed_ms 104, daemon_ms 85, messages 21
- 2026-12-31 09:07, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff, elapsed_ms 40, daemon_ms 32, messages 23
- 2026-12-31 09:07, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff, elapsed_ms 34, daemon_ms 24, messages 25
- 2026-12-31 09:07: connection_let_go, how release

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
