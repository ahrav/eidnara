## Title
[pi] memory does not come back

## Description
my rules are missing in a new session

## Environment
- Eidnara: 0.1.0
- Pi: 1.10.0
- OS: linux x64
- Node: 24.24.0

## User configuration
- `$schema` is set
- `history_summarizer.model` is set
- `memory.pasted_text.enabled`: false
- `context_researcher.disable`: true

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
- storage: pass (healthy)
- model 1 of the summarizer: amazon-bedrock, us.anthropic.claude-haiku-4-5-20251001-v1:0
- last failed summary: left out, since it can be of another session

## Log
- a file of 19 KB
- lines read from its end: 131
- 74 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- fold_authority, kind native: once, 2026-12-31 01:49
- configuration, state admitted, enabled true: 3 times, 2026-12-31 01:49 to 2026-12-31 01:52, warnings 0 at most
- fold_authority, kind eidnara: 2 times, 2026-12-31 01:50 to 2026-12-31 01:52
- pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false: 2 times, 2026-12-31 01:50 to 2026-12-31 01:52, elapsed_ms 49 at most, daemon_ms 19 at most, messages 5 at most
- pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false: 4 times, 2026-12-31 01:50 to 2026-12-31 01:52, elapsed_ms 24 at most, daemon_ms 12 at most, messages 9 at most

The last 12 of these in their order:
- 2026-12-31 01:49: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 01:49: fold_authority, kind native
- 2026-12-31 01:50: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 01:50: fold_authority, kind eidnara
- 2026-12-31 01:50, session 1: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 49, daemon_ms 14, messages 1
- 2026-12-31 01:50, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 23, daemon_ms 12, messages 3
- 2026-12-31 01:50, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 19, daemon_ms 9, messages 5
- 2026-12-31 01:52: configuration, state admitted, warnings 0, enabled true
- 2026-12-31 01:52: fold_authority, kind eidnara
- 2026-12-31 01:52, session 1: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 43, daemon_ms 19, messages 5
- 2026-12-31 01:52, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 24, daemon_ms 12, messages 7
- 2026-12-31 01:52, session 1: pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 20, daemon_ms 8, messages 9

Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.
