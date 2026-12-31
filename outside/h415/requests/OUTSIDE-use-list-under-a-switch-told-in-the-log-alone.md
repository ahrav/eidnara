OUTSIDE use: under a keeping switch the list is confirmed in one line of the daemon's log alone, by a counter's name that no command shows

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h415 (use, usability; host x86_64; for the source's statement O3.3). Build: origin/main `3081c94d76`, installed by the README's Install block, Pi 1.10.0 (RPC mode) and OpenCode 1.19.6 (`opencode serve`), a scripted Bedrock peer. One run a cell.

**What I did.** A person has `retention.transient_tools` in the file and turns on, one at a time, each switch that makes Eidnara keep or send more (the table `OUTSIDE-use-table-1-switches.md` has the cells). Behind each scripted day I read every place where the product could say that the listed tool's result was left out, or that both settings are in force: the notices and the status of the session, `eidnara doctor` before the first start and behind the day, `eidnara daemon status`, the plugin's log and the daemon's log.

**What I saw, by count over 61 cases with a list** (`rig/words.sh` over `~/research/outside/h415/run/*.out`, `.doctor0`, `.doctor1`, `.dstatus`, `.plog`, `.dlog`; the case names stand in the table):

| Place | Lines that hold "transient" or "retention", in 61 cases |
|---|---|
| the session's notices and `/eidnara-status` | 0, but for the search's own sentence in `wfl`, quoted below (the status has 25 lines in Pi and the same 25 with the list alone, with source capture and with the review: only figures differ; in OpenCode two statuses of 85 lines together, none on the list, on source capture or on the review) |
| `eidnara doctor`, before and behind the day | 0 and 0 |
| `eidnara daemon status` | 0 |
| the plugin's log | 0 |
| the daemon's log, in the 36 cases without source capture | 0 |
| the daemon's log, in the 25 cases with `source_capture.enabled` or `memory_reviewer.enabled` (which turns it on) | 1 line a case: `daemon: left out a transient tool's result or the answer to one: transient_source_capture`; and in the 8 of them where a listed command failed in Pi with capture on, 1 more: `daemon: left out a transient tool's result or the answer to one: transient_failed_command` |

Three places do say that something was withheld, each behind an act of its own: the answer of `/eidnara-wrapup` ("compacted 37 messages into 7 history_segments; 2 tool results were withheld from the summary; takes effect on your next message (1 round)"), a search that finds nothing ("What Eidnara withheld by `retention.transient_tools` is in no memory and no summary, so no search finds it. A tool that only reads can be run again for a fresh result."), and the report of `eidnara doctor --issue` ("- `retention.transient_tools` is set", "- `source_capture.enabled`: true", "- `memory_reviewer.enabled`: true"; no name of a tool and no text of a result, as the CLI's README says). None of them says that source capture or the review left the result out.

**Where it misleads or stops.**

1. The log's line ends in a counter's name. `transient_failed_command` is the one sign that the consent the person gave with `source_capture.enabled` ("the consent for failed-command facts", the schema's words) yields no fact for the shell: in the control `pfu` the next session's search finds `category=TOOL_FAILURE … > deploy failed: the harbor corridor is closed: zqpfuf`, in `wfl` with `bash` listed it finds nothing. No document holds the line: `grep -rn "left out a transient" README.md docs packages/cli/README.md` gives 0 lines.
2. The counts behind the line are kept and reach no command. `docs/host-wire-protocol.md` (lines 736 to 755) specifies `metrics.source_capture` in the status, with `transient_source_capture` and `transient_failed_command`. `eidnara daemon status --json` has the keys `aws_credentials, bedrock_endpoint, checks, command, effects, memory_capture, network, ok, readiness, reason, remediation, schema, state, versions` and no such object; `eidnara-host status` prints 570 bytes without it; `grep -rln source_capture packages/cli/src` gives no file.
3. The line is written once a route (`crates/daemon/src/source_capture.rs:625`, `leave_out`, `tools.note_told`), and only where source capture is on. So a person with the list alone has no line at all, and one with source capture cannot tell two skips from two hundred.
4. The doctor already has the form that is missing. With every switch on it prints for one of them "INFO Pasted blocks, by the files that doctor reads: memory.pasted_text.enabled is true, so fenced blocks of new messages can be kept for search." and for a key without effect "WARN These keys in your configuration have no effect: shadow_embedding." For `source_capture.enabled`, `memory_reviewer.enabled`, `memory.statement_reading` and the list it prints nothing (`run/psd.doctor0`: "Summary: PASS 8 / WARN 0 / FAIL 0").
5. The documents of the switches do not name the list. Lines that name source capture or the review: README 21, the CLI's README 3, `docs/memory-reviewer-operations.md` 116; of these, lines that hold "transient": 0, 0 and 0. The answer to "does the review read what my listed tool printed?" stands in two descriptions of the schema ("Also turns on source_capture and contradiction_candidates, whose rows a review reads" and "The results of a tool that retention.transient_tools names are left out, and so is the model's answer to them") and in four words of the README's own paragraph ("a captured source"). README line 2044 says without a limit: "`source_capture.enabled` stores the text of your messages, the results of tools and the project documents for later lookups, and `memory_reviewer.enabled` stores them too."

**The statement.** For the first half this is evidence for it: each of the 25 log lines stands for a result that stood in 0 files. For the second half ("a path that needs persistence reports unsupported use"): the report exists, in a file that the README names only for configuration warnings, in a word that is a counter's name.

**What I would change.** (a) `eidnara daemon status`: one line from the counters that the daemon already keeps, as "Source capture: left out N results of transient tools and M failed commands since the daemon started". (b) `eidnara doctor`: an INFO line beside the one for pasted blocks, by the files that it reads: how many entries the list has, and where `source_capture.enabled` or `memory_reviewer.enabled` is true, that both leave a listed tool's results out. Seat h276's finding `which-list-in-force` asked for the list in the status; this adds the pairing with the switches and is no second request for that line. (c) One clause in README line 2044 and one sentence under "Review reads" of the review's document: results of a tool in `retention.transient_tools` are not stored and not read.

**The records.** `~/research/outside/h415/run/` (every case's `.scan`, `.doctor0`, `.doctor1`, `.dstatus`, `.dlog`, `.plog`), `run/q-issue-report.md` (the report), `run/w-status-after-rd.json` and `run/w-host-status.txt` (the two statuses).
