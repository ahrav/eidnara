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
- list of sessions: unavailable

## Daemon
- storage: info
- model 1 of the summarizer: another provider, another model
- last failed summary: nothing to tell

## Log
- a file of 98 KB
- lines read from its end: 534
- 487 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- pass, decision HARD, served_from transform, applied true, summary_begun true: 16 times, 2026-12-31 08:50 to 2026-12-31 08:50, elapsed_ms 92 at most, daemon_ms 73 at most, messages 25 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy: 2 times, 2026-12-31 08:50 to 2026-12-31 08:50, elapsed_ms 90 at most, daemon_ms 81 at most, messages 21 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff: 4 times, 2026-12-31 08:50 to 2026-12-31 08:50, elapsed_ms 75 at most, daemon_ms 67 at most, messages 25 at most
- configuration, state admitted, enabled true: 4 times, 2026-12-31 08:50 to 2026-12-31 08:50, warnings 0 at most
- fold_authority, kind eidnara: 4 times, 2026-12-31 08:50 to 2026-12-31 08:50
- pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false: 4 times, 2026-12-31 08:50 to 2026-12-31 08:50, elapsed_ms 122 at most, daemon_ms 83 at most, messages 17 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false: 3 times, 2026-12-31 08:50 to 2026-12-31 08:50, elapsed_ms 26 at most, daemon_ms 17 at most, messages 3 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun true: 6 times, 2026-12-31 08:50 to 2026-12-31 08:50, elapsed_ms 64 at most, daemon_ms 58 at most, messages 21 at most
- connection_let_go, how release: 4 times, 2026-12-31 08:50 to 2026-12-31 08:50

The last 40 of these in their order:
- 2026-12-31 08:50, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 64, daemon_ms 56, messages 11
- 2026-12-31 08:50, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 71, daemon_ms 64, messages 13
- 2026-12-31 08:50, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 69, daemon_ms 62, messages 15
- 2026-12-31 08:50, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 69, daemon_ms 62, messages 17
- 2026-12-31 08:50, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 75, daemon_ms 68, messages 19
- 2026-12-31 08:50, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 73, daemon_ms 66, messages 21
- 2026-12-31 08:50, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 80, daemon_ms 73, messages 23
- 2026-12-31 08:50, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 74, daemon_ms 67, messages 25
- 2026-12-31 08:50: connection_let_go, how release
- 2026-12-31 08:50: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:50: fold_authority, kind eidnara
- 2026-12-31 08:50, session 2: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 51, daemon_ms 17, messages 1
- 2026-12-31 08:50, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 26, daemon_ms 17, messages 3
- 2026-12-31 08:50, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 26, daemon_ms 18, messages 5
- 2026-12-31 08:50, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 48, daemon_ms 40, messages 7
- 2026-12-31 08:50, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 60, daemon_ms 51, messages 9
- 2026-12-31 08:50, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 59, daemon_ms 53, messages 11
- 2026-12-31 08:50, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 63, daemon_ms 56, messages 13
- 2026-12-31 08:50: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:50: fold_authority, kind eidnara
- 2026-12-31 08:50, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 30, daemon_ms 23, messages 15
- 2026-12-31 08:50, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 92, daemon_ms 54, messages 15
- 2026-12-31 08:50, session 2: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 33, daemon_ms 26, messages 17
- 2026-12-31 08:50, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 57, daemon_ms 48, messages 17
- 2026-12-31 08:50, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 64, daemon_ms 58, messages 19
- 2026-12-31 08:50, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy, elapsed_ms 90, daemon_ms 81, messages 19
- 2026-12-31 08:50, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 43, daemon_ms 36, messages 21
- 2026-12-31 08:50, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy, elapsed_ms 65, daemon_ms 56, messages 21
- 2026-12-31 08:50, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff, elapsed_ms 51, daemon_ms 44, messages 23
- 2026-12-31 08:50, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff, elapsed_ms 75, daemon_ms 67, messages 23
- 2026-12-31 08:50, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff, elapsed_ms 29, daemon_ms 22, messages 25
- 2026-12-31 08:50, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff, elapsed_ms 52, daemon_ms 44, messages 25
- 2026-12-31 08:50: connection_let_go, how release
- 2026-12-31 08:50: connection_let_go, how release
- 2026-12-31 08:50: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:50: fold_authority, kind eidnara
- 2026-12-31 08:50, session 3: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 49, daemon_ms 15, messages 1
- 2026-12-31 08:50, session 3: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 25, daemon_ms 16, messages 3
- 2026-12-31 08:50, session 3: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 25, daemon_ms 16, messages 5
- 2026-12-31 08:50: connection_let_go, how release

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
