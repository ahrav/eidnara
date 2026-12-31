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
- a file of 5166 KB
- lines read from its end: 11069
- older lines stand ahead of these in the log and were not read
- 0 lines of free text, as each line of an earlier version is, are not in this report
- no line of the session of this report stands among those that were read

What stands in it, by kind, in UTC:
- configuration, state admitted, enabled true: once, 2026-12-31 09:12, warnings 0 at most
- fold_authority, kind eidnara: once, 2026-12-31 09:12
- connection_let_go, how release: once, 2026-12-31 09:12

The last 3 of these in their order:
- 2026-12-31 09:12: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 09:12: fold_authority, kind eidnara
- 2026-12-31 09:12: connection_let_go, how release

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
