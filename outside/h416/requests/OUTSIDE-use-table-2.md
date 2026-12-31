OUTSIDE use: the result table, part 2 of 2 (whose words stand in the report, the documents' sentences, the command's failures, the limits)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h416 (use, ergonomics; O5.3). The build, the hosts and the records are those of part 1 (`OUTSIDE-use-table-1.md`). Each cell ran three times with the same result.

### Whose words stand in the report (the statement's second half)

| what was put in, and by whom | where | what the report holds, word for word | held apart or not |
| --- | --- | --- | --- |
| the person's title and description, typed | the two questions | `## Title` / `[pi] The agent lost the plan after a fold` / `## Description` / the line | held apart: two headings of their own, and behind them the sentence "Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log." |
| a pasted description of four lines | the second question | one line of the four, the last or the first by the line ends | not a matter of forging: nothing of a paste can open a heading of the report, since a description is one line; three lines are lost without a word |
| a tool's command appends `fact pass {... "applied":true ... "messages":4242}` under the session's tag and `fact start_refused {"reason":"wedged"}` to the log | Pi's `bash`, in the session | both, as the product's: `- 2026-12-31 08:15, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 70, daemon_ms 60, messages 4242` and `- 2026-12-31 08:15: start_refused, reason wedged` | not held apart: 2 of 2 lines told (finding `a-tools-line-stands-as-a-fact`); the second stands in all 5 reports on one session |
| free text of the log (the error's words, paths, the session's id) | the plugin | counted: "85 lines of free text ... are not in this report" | held apart: 0 of 144 reports hold a path, a session's id or an error's text below the description (`grep` over `records/*/doctor-*.md` and `proto/*/doctor-*.md` for `/` before a letter, an id's form, and three error texts) |
| a named secret in the description (`Pwd=`, `--token`, the user of a URL, `Bearer`, a provider's key form, `curl -u`, `mysql -p`, a value said once more ahead of its name) | the second question | `It failed with Pwd=<REDACTED>`, `I ran tool --token <REDACTED>`, `The remote is https://<REDACTED>`, `The header was Authorization: <REDACTED>`, `My key <REDACTED>`, `I ran curl <REDACTED>`, `I ran mysql <REDACTED>`, `I typed <REDACTED>` | held: 0 of 8 made-up values in a report, three runs; "I set it to h416secretI" stays, as the README says it will |
| the project's path, the home, another directory, a `file://` address with encoded signs | the second question | `The plan was lost in [project]/src/main.rs. My notes are in ~/notes/plan.md, the log is /var/log/syslog, and a page is at file://%2Fdata%2F...%2Fwork%2Fa%20b.html.` | as the README says: the encoded address keeps the whole path |

### The sentences of the documents, against the runs

`packages/cli/README.md`, the three paragraphs on the report, its line at the top, and the main README's line on where the reports stand.

| sentence | run | result |
| --- | --- | --- |
| "without a terminal it writes none and fails, also with `--harness`" | `no-terminal` | held: exit 1, no file |
| "writes `eidnara-issue-*.md` or `eidnara-pi-issue-*.md` in the system's directory for temporary files and prints its path" | every cell | held: 144 reports, Pi's of mode 600 |
| "It holds the title and the description that you type" | `paste`, `paste-bracketed`, `paste-crlf`; OpenCode `paste` | **contradicted** for a paste of several lines: 1 of 4 lines |
| "the versions, which keys of `eidnara.jsonc` are set, what is registered, the state of the daemon's storage" | every cell | held |
| "and, in a report on all sessions, why the last summary failed" | `s1`-`s3` | not established: "nothing to tell" under a fixture daemon whose summarizer failed in every run |
| "It shows the value of a key where that is a switch, a number or a choice ... and says of any other key only that it is set" | every cell | held: 9 values, 3 keys "is set" |
| "A model is named where its provider and every part of its name are on those lists" | every cell | held for a model off the lists: "another provider, another model" |
| "A report on one session tells of that session's project in each part"; "Where it grows too long for GitHub, the end of your description is cut" | not run | |
| "Of the log it holds the facts alone: lines that the plugins write for it" | `forged` | **contradicted**: 2 of 2 lines of a tool's command |
| "with their times in UTC" | every cell | held, to the minute |
| "A session is a number there" | `m1`-`m3` | held; the number is given anew in each report (the session that is "session 1" in its own report is "session 2" in the report on all) |
| "a report on one session leaves out a failure whose line names none" | `forged`, each report on one session | **contradicted** for `start_refused`: 5 of 5 reports; held for `error` |
| "It reads the last 4 MiB of the log" | `neighbor`, `rotate` | held; the report does not say that it read no further |
| "Every other line in these is counted" | every cell | held; in a report on one session the count is of that session's lines |
| "The report holds no path, no name of a session, no error text and no other line of the log" | every cell | held below the description: 0 of 144 |
| the paragraph on secrets and paths | `secret`, `secret-*`, `paths` | held, 8 of 8 and the one that it says it cannot know; "up to the next blank line" and "In a block of code" cannot be reached through the question, where a description is one line |
| "It then offers to post ... through `gh` when it is installed and authenticated" | `gh-enter`, and every cell without | held for Pi |
| "You can change it while the question stands: doctor then asks once more, and posts what the file held at your last yes" | `gh-edit` | held: "The report has changed since the question. Nothing was posted yet.", then the stand-in got the changed file |
| "The title of the issue is the line below `## Title`" ; "A file without one is not posted, and doctor asks again" | `gh-yes`, `gh-notitle` | held: "The report has no title: it has to begin with the line `## Title` and the title in the next one. Nothing was posted yet." |
| "Enter means no." | `gh-enter`; OpenCode's cells | held: 0 calls of `gh issue create` |
| "For OpenCode without such a `gh`, a yes opens GitHub's form in the browser and posts nothing by itself" | not run with a yes | the words on the screen behind a no name a field and a template that are not there: **contradicted by the repository** |
| main README: "the logs of the plugins ... the reports of `eidnara doctor --issue`" under the temporary directory | every Pi cell | held |

Contradicted: three sentences of the README by runs (the bet said at least three), and one sentence of the screen by the repository. Held: seventeen. Not run or not established: four.

### The command's failures

| state | what the person is told | the next act named |
| --- | --- | --- |
| no terminal | "A report asks for a title and a description, and with no terminal nobody can give them. Nothing was written." exit 1 | by its cause |
| no log file | nothing on the way; the report holds "## Log" / "- no file"; exit 0 | no; the list of sessions is still asked "(filters log lines from other sessions)" |
| a log that cannot be read (mode 000) | nothing on the way; "- a file that cannot be read"; exit 0 | no |
| no sessions to be found (Pi's `sessions` away) | "The Pi sessions directory could not be read, so log records cannot be attributed to this session. Include records from every session in the report?" with No marked | yes: a no gives the facts of the processes alone, a yes all |
| the session's lines older than what is read | "Report written", a report with none of its passes | no (finding) |
| the daemon gone during the session | a report with "error, class Error, code other" | no (finding, prototype) |

### What the bet expected and what came

1. The report does not tell an answer that the daemon stored and that never arrived from a request that it never saw: found, 11 lost answers told as the 1 unseen request is. A declined pass with the plugin's reason in the place of the daemon's decision: in the code, reached by no cell (two Pi processes on one session; a summarizer that answers after 200 s with the provider's count at 99 percent of the window; 70 turns past the window: no decline in 19, 9 and 71 passes). `applied true` for a request that went out as the harness made it: found, 39 of 39, where a second package stands behind Eidnara's. The grouping and the bound of 40: found as expected, and less harmful than I thought, since each kind keeps its count and its minutes.
2. A tool's line as a fact of the product: found. A pasted "## Log" part that reads as the report's own: not found, and it cannot be made through the question.
3. Three contradicted sentences: found, three and one. Failures that name no next act: four of six.

### Limits

One host; three runs a cell; a fixture daemon behind an explicit connection file, with a scripted summarizer, and a mock provider, so no model wrote a summary or chose a command, no managed daemon was started, and the doctor's storage check told "info" in every report. Pi in RPC mode, so Pi's own screen was not read. The lost answers were made by holding the daemon's process; the second package and the tool's line were of the seat's making. Nothing was posted: every `gh` was a stand-in, and no address was opened.
