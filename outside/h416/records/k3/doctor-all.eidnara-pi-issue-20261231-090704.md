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
- lines read from its end: 393
- 346 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- configuration, state admitted, enabled true: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06, warnings 0 at most
- fold_authority, kind eidnara: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06
- pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06, elapsed_ms 121 at most, daemon_ms 81 at most, messages 1 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06, elapsed_ms 28 at most, daemon_ms 18 at most, messages 3 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun true: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06, elapsed_ms 29 at most, daemon_ms 19 at most, messages 5 at most
- pass, decision HARD, served_from transform, applied true, summary_begun true: 15 times, 2026-12-31 09:06 to 2026-12-31 09:06, elapsed_ms 72 at most, daemon_ms 64 at most, messages 25 at most
- pass, decision error, served_from raw, applied false: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06, elapsed_ms 7 at most, daemon_ms 0 at most, messages 19 at most
- capture, event pending, class Error, code other: 4 times, 2026-12-31 09:06 to 2026-12-31 09:06
- error, class Error, code other: 10 times, 2026-12-31 09:06 to 2026-12-31 09:06
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary recovering: once, 2026-12-31 09:06, elapsed_ms 107 at most, daemon_ms 88 at most, messages 21 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff: 2 times, 2026-12-31 09:06 to 2026-12-31 09:06, elapsed_ms 43 at most, daemon_ms 32 at most, messages 25 at most
- connection_let_go, how release: 3 times, 2026-12-31 09:06 to 2026-12-31 09:06

The last 40 of these in their order:
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 60, daemon_ms 51, messages 11
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 65, daemon_ms 57, messages 13
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 68, daemon_ms 60, messages 15
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 63, daemon_ms 56, messages 17
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 65, daemon_ms 58, messages 19
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 69, daemon_ms 61, messages 21
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 72, daemon_ms 64, messages 23
- 2026-12-31 09:06, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 67, daemon_ms 60, messages 25
- 2026-12-31 09:06: connection_let_go, how release
- 2026-12-31 09:06: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 09:06: fold_authority, kind eidnara
- 2026-12-31 09:06, session 2: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 49, daemon_ms 15, messages 1
- 2026-12-31 09:06, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 27, daemon_ms 17, messages 3
- 2026-12-31 09:06, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 25, daemon_ms 17, messages 5
- 2026-12-31 09:06, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 49, daemon_ms 41, messages 7
- 2026-12-31 09:06, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 57, daemon_ms 49, messages 9
- 2026-12-31 09:06, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 55, daemon_ms 47, messages 11
- 2026-12-31 09:06, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 57, daemon_ms 49, messages 13
- 2026-12-31 09:06, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 60, daemon_ms 53, messages 15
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
- 2026-12-31 09:06, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary recovering, elapsed_ms 107, daemon_ms 88, messages 21
- 2026-12-31 09:06, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff, elapsed_ms 43, daemon_ms 32, messages 23
- 2026-12-31 09:06, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff, elapsed_ms 32, daemon_ms 24, messages 25
- 2026-12-31 09:06: connection_let_go, how release

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
