## Title
[pi] The agent lost the plan after a fold

## Description
The plan was lost in [project]/src/main.rs. My notes are in ~/notes/plan.md, the log is /var/log/syslog, and a page is at file://%2Fdata%2Ftsw%2Ftmp%2Fh416.wCvYYA%2Ft%2Fpi-e2e-1798707086354-yuq425%2Fwork%2Fa%20b.html.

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
- a file of 99 KB
- lines read from its end: 536
- 37 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- configuration, state admitted, enabled true: 4 times, 2026-12-31 08:51 to 2026-12-31 08:51, warnings 0 at most
- fold_authority, kind eidnara: 4 times, 2026-12-31 08:51 to 2026-12-31 08:51
- pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false: once, 2026-12-31 08:51, elapsed_ms 50 at most, daemon_ms 16 at most, messages 1 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false: once, 2026-12-31 08:51, elapsed_ms 25 at most, daemon_ms 16 at most, messages 3 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun true: once, 2026-12-31 08:51, elapsed_ms 26 at most, daemon_ms 17 at most, messages 5 at most
- connection_let_go, how release: 4 times, 2026-12-31 08:51 to 2026-12-31 08:51

The last 15 of these in their order:
- 2026-12-31 08:51: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:51: fold_authority, kind eidnara
- 2026-12-31 08:51: connection_let_go, how release
- 2026-12-31 08:51: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:51: fold_authority, kind eidnara
- 2026-12-31 08:51: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:51: fold_authority, kind eidnara
- 2026-12-31 08:51: connection_let_go, how release
- 2026-12-31 08:51: connection_let_go, how release
- 2026-12-31 08:51: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 08:51: fold_authority, kind eidnara
- 2026-12-31 08:51, session 1: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 50, daemon_ms 16, messages 1
- 2026-12-31 08:51, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 25, daemon_ms 16, messages 3
- 2026-12-31 08:51, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun true, elapsed_ms 26, daemon_ms 17, messages 5
- 2026-12-31 08:51: connection_let_go, how release

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
