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
- last failed summary: nothing to tell

## Log
- a file of 293 KB
- lines read from its end: 1516
- 1383 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- error, class Error, code other: 2 times, 2026-12-31 08:17 to 2026-12-31 08:17
- pass, decision cancelled, served_from raw, applied false: once, 2026-12-31 08:17, elapsed_ms 3000 at most, daemon_ms 0 at most, messages 19 at most
- error, class HostCallError, code request_deadline: 2 times, 2026-12-31 08:16 to 2026-12-31 08:17
- pass, decision error, served_from raw, applied false: 4 times, 2026-12-31 08:16 to 2026-12-31 08:17, elapsed_ms 5009 at most, daemon_ms 0 at most, messages 19 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy: 7 times, 2026-12-31 08:17 to 2026-12-31 08:17, elapsed_ms 39 at most, daemon_ms 31 at most, messages 49 at most
- configuration, state admitted, enabled true: 6 times, 2026-12-31 08:16 to 2026-12-31 08:17, warnings 0 at most
- fold_authority, kind eidnara: 6 times, 2026-12-31 08:16 to 2026-12-31 08:17
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false: 6 times, 2026-12-31 08:16 to 2026-12-31 08:17, elapsed_ms 33 at most, daemon_ms 24 at most, messages 3 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun true: 7 times, 2026-12-31 08:16 to 2026-12-31 08:17, elapsed_ms 119 at most, daemon_ms 100 at most, messages 21 at most
- start_refused, reason wedged: once, 2026-12-31 08:17
- pass, decision HARD, served_from transform, applied true, summary_begun true: 77 times, 2026-12-31 08:16 to 2026-12-31 08:17, elapsed_ms 90 at most, daemon_ms 84 at most, messages 4242 at most
- pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false: 7 times, 2026-12-31 08:16 to 2026-12-31 08:17, elapsed_ms 117 at most, daemon_ms 82 at most, messages 14 at most
- connection_let_go, how release: 7 times, 2026-12-31 08:16 to 2026-12-31 08:17

The last 40 of these in their order:
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 74, daemon_ms 68, messages 45
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 76, daemon_ms 68, messages 47
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 81, daemon_ms 75, messages 49
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 80, daemon_ms 73, messages 51
- 2026-12-31 08:17, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy, elapsed_ms 24, daemon_ms 17, messages 11
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 53, daemon_ms 46, messages 13
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 83, daemon_ms 75, messages 15
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 80, daemon_ms 74, messages 17
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 83, daemon_ms 74, messages 19
- 2026-12-31 08:17, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy, elapsed_ms 24, daemon_ms 18, messages 21
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 53, daemon_ms 46, messages 23
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 79, daemon_ms 71, messages 25
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 79, daemon_ms 72, messages 27
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 82, daemon_ms 75, messages 29
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 84, daemon_ms 76, messages 31
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 79, daemon_ms 73, messages 33
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 85, daemon_ms 78, messages 35
- 2026-12-31 08:17, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy, elapsed_ms 26, daemon_ms 20, messages 37
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 85, daemon_ms 77, messages 39
- 2026-12-31 08:17, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy, elapsed_ms 36, daemon_ms 29, messages 41
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 86, daemon_ms 79, messages 43
- 2026-12-31 08:17, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy, elapsed_ms 27, daemon_ms 20, messages 45
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 84, daemon_ms 77, messages 47
- 2026-12-31 08:17, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary busy, elapsed_ms 32, daemon_ms 25, messages 49
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 79, daemon_ms 72, messages 51
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 90, daemon_ms 84, messages 53
- 2026-12-31 08:17, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 77, daemon_ms 71, messages 55
- 2026-12-31 08:17: connection_let_go, how release
- 2026-12-31 08:17: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:17: fold_authority, kind eidnara
- 2026-12-31 08:17, session 2: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 47, daemon_ms 13, messages 1
- 2026-12-31 08:17, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 23, daemon_ms 14, messages 3
- 2026-12-31 08:17, session 2: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 22, daemon_ms 14, messages 5
- 2026-12-31 08:17, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 40, daemon_ms 33, messages 7
- 2026-12-31 08:17, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 50, daemon_ms 42, messages 9
- 2026-12-31 08:17, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 70, daemon_ms 60, messages 4242
- 2026-12-31 08:17: start_refused, reason wedged
- 2026-12-31 08:17, session 2: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 31, daemon_ms 23, messages 12
- 2026-12-31 08:17, session 2: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 50, daemon_ms 43, messages 14
- 2026-12-31 08:17: connection_let_go, how release

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
