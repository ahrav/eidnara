OUTSIDE use: the result table, part 1 of 2 (the walk, and what the report says of each pass against what the model was sent)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h416 (use, ergonomics; O5.3). Build `origin/main` at `3081c94d76841f24ae4b29fe88f2b1def6593ce0`; x86_64; Bun 1.3.14, Node.js 24.24.0; the repository's pinned Pi 1.10.0 in RPC mode and OpenCode 1.19.6 as `opencode serve`, each with the built plugin, the fixture daemon (`direct_host_fixture`) and the repository's mock provider. Every cell ran three times; the counts below are sums over the three runs unless a row says otherwise, and the three runs agreed in each count. Records: `outside/h416/records/` on `eid-outside/eid-1/outside-h416-ergonomics`; rig: `packages/e2e-tests/outside-h416/` (`walk.ts`, `walk-oc.ts`, `table.ts`); the commands stand in `outside/h416/README.md`.

### The walk, in the person's seat

| step | what stands on the screen | what I note |
| --- | --- | --- |
| `eidnara doctor --issue --harness pi` with no terminal | "A report asks for a title and a description, and with no terminal nobody can give them. Nothing was written." exit 1, 0.1 s | names its cause; as the README says |
| the same at a terminal | "Eidnara for Pi Issue Report", then "Issue title" (grey: "Short summary of the Pi problem") | |
| | "Issue description" (grey: "Describe what happened, what you expected, and repro steps") | one line is taken; a paste of several lines keeps one (finding `pasted-description-keeps-one-line`) |
| | "Which Pi session is this issue about? (filters log lines from other sessions)": the five newest, each as `<directory> — <session id>`, the first with "(most recent)", then "All sessions (no filtering)" | a session is named by its directory and its id, and of several sessions of one directory only "(most recent)" says which is whose; the sixth newest cannot be picked; asked also where there is no log to filter (cells `no-log`, `unreadable-log`) |
| | "Report written to `<TMPDIR>/eidnara-pi-issue-<date>-<time>.md`" (mode 600) | the whole run took 2.2 s at the rig's typing; the README's place |
| no `gh` that is logged in | "gh CLI is unavailable or not authenticated; printing report for manual issue creation", the whole report, "Open https://github.com/ahrav/eidnara/issues/new and attach `<file>`", "Issue report ready", exit 0 | three typed answers in all |
| a `gh` that is logged in (a stand-in) | "This posts the report at `<file>` as a public issue on GitHub under your name. You may not be able to delete it yourself. Read the report. Eidnara hides what looks like a secret and cannot know all of them. Post it?" with No marked | Enter posted nothing (0 calls of `gh issue create` in 3 runs); `y` and Enter gave the stand-in the file's bytes and the title of its second line |
| OpenCode: `--harness opencode` | the same two questions; the list names a session by its title and id; "Post it?" is asked with or without `gh`; behind a no: "Open this URL and paste the contents of `<file>` into the Diagnostics field:" and an address with `template=bug_report.yml` | the repository has no such template and no such field (finding `opencode-flow-names-a-form-field-that-is-not-there`) |

### What the report says of each pass, against what the model was sent

"With the daemon's output" means that the request's messages held `<session-history>`. A pass is one `fact pass` line of the plugin's log; the report tells each as a line "pass, decision ..., served_from ..., applied ..." by kind, and the newest 40 facts of the report once more in their order.

| cell | sessions, passes | requests with the daemon's output | the report's line for the pass that differs, word for word | told, told wrongly, not told |
| --- | --- | --- | --- | --- |
| `plain`, Pi: a rule and twelve turns | 12, 156 | 156 of 156 | `pass, decision HARD, served_from transform, applied true, summary_begun true` | told: 156 of 156 `applied true` |
| `plain`, OpenCode | 3, 39 | 39 of 39 (beside one request a session for its title) | the same words | told |
| `paused`, Pi: the daemon held for one turn, ahead of the request | 6, 78 | 72 of 78; 6 went out as Pi made them | `error, class HostCallError, code request_deadline` and `pass, decision error, served_from raw, applied false, elapsed_ms 5009, daemon_ms 0, messages 19` | told: 6 of 6 `applied false`; the daemon ran no pass for them |
| `paused`, OpenCode | 3, 39 | 36 of 39 | `pass, decision error, served_from raw, applied false, elapsed_ms 5008, daemon_ms 0, messages 19` | told |
| `crashed`, Pi: the daemon ended for two turns | 3, 39 | 33 of 39 | `error, class Error, code other` and `pass, decision error, served_from raw, applied false, elapsed_ms 7, daemon_ms 0, messages 17` | told that nothing was applied; the cause not told, 6 of 6 (finding `report-names-no-cause-when-the-daemon-is-gone`, with a prototype) |
| `stopped`, Pi: the person stops a turn that waits for the daemon | 3, 39 | 36 of 36; the stopped turn sent none | `pass, decision cancelled, served_from raw, applied false, elapsed_ms 3000, daemon_ms 0, messages 19` | told |
| `long`, Pi: 49 passes, the fourth with the daemon held | 3, 147 | 144 of 147 | by kind: `pass, decision error, served_from raw, applied false: once, 2026-12-31 08:15, ...`; in the list in order: absent, since it holds the newest 40 facts | told by kind and minute; its place among the folds not told |
| `caught`, Pi: the daemon held 10 to 40 ms behind a turn's start | 3, 57 | 45 of 57 | `error, class HostCallError, code request_deadline` and `pass, decision error, served_from raw, applied false, elapsed_ms 5006, daemon_ms 0, messages 19` | 12 of 12 `applied false` told. Not told: in 11 of the 12 the daemon completed the pass and moved its stored coverage by 2 or 4; they read as the twelfth, which it never received (finding `report-cannot-tell-a-lost-answer`, with a prototype) |
| `undone`, Pi: a second package puts Pi's own messages back | 3, 39 | 0 of 39 | `pass, decision HARD, served_from transform, applied true, summary_begun true: 10 times, ...` and "other packages: 1" in another section | told wrongly: 39 of 39 `applied true` for requests that went out as Pi made them (finding `report-says-applied-for-requests-sent-raw`) |
| `twins`, Pi: two Pi processes typed into one session file at once | 3, 57 | 57 of 57 | no decline, no error | told; both windows carry one session number |
| a summarizer whose every run fails (`s1`-`s3`), Pi | 3, 39 | 39 of 39, none folded: 3, 5, ... 27 messages | `pass, decision SOFT+, served_from transform, applied true, summary_begun false, no_summary backoff: 10 times` | told: the report says why no summary began. "last failed summary: nothing to tell" in the report on all sessions: the doctor's storage check cannot ask a fixture daemon, so the README's "why the last summary failed" is not established either way |
| the report on all sessions of the six kinds (`m1`-`m3`: 108 passes, 5 of them unapplied in 4 sessions) | | | `pass, decision error, served_from raw, applied false: 4 times, ...` and `pass, decision cancelled, ...: once`; in the list in order 35 lines of two sessions, 0 of the 5 | told by kind; which session, and where in it, not told |
| the sixth newest session (`plain` in `m1`-`m3`) | | | not in the list of sessions | can be reported only among all |
| `neighbor`: a session whose lines stand 5 MiB back | 3, 39 | 36 of 39 | "a file of 5166 KB", "lines read from its end: 11069", "0 lines of free text ..." | not told: 0 of 13 passes a report, and no word that the session's lines were not read (finding `report-reads-four-mebibytes-and-does-not-say-so`) |
| `rotate`: the log set aside at 16 MiB inside a session | 3, 39 | 36 of 39 | all 14 facts of the session; "a file of 19 KB" above "lines read from its end: 11125" | told: the file that was set aside is read |

**Sums.** Pi at the tip: 699 passes in 51 sessions. (Added at 09:20 UTC, behind the lead's answer: with automatic capture on, `k1`-`k3`, 78 more passes of `plain` and `crashed`, with no disagreement, and with the second package ahead of Eidnara's, `uf1`-`uf3`, 39 more, with none; in OpenCode with a plugin of the person's own behind Eidnara's, `ocu1`-`ocu3`, 39 passes told `applied true` and 0 of 39 requests with the history block; the count of reports in part 2 is that of the branch's end, 180.) In 660 passes of ten kinds of session `applied` agreed with what the model was sent, pass for pass (0 said applied and sent as Pi made them, 0 said not applied and sent with the daemon's output). In the 39 passes of `undone` it did not, 39 of 39. OpenCode: 78 passes, 0 disagreements. The daemon's own count of passes (two lines of its log a pass) agreed with the plugin's facts wherever the log held the whole session: one fewer than the facts in `paused` and `stopped` (the held turn), equal in `plain`, `undone`, `twins`, `forged`.

**For the statement's first half.** The report's word `applied` is the plugin's at the return of its own handler. It was right wherever nothing stood behind that handler, and wrong for every request where a second package did. It never says what the daemon holds: an answer that the daemon stored and that was lost reads, word for word, like a request that never reached it, and by D78 the history has advanced in the first case. With the prototype the report says `kind outcome_unknown` there, which is as much as the plugin knows.

The second half, the documents' sentences, the command's failures and the limits stand in part 2.
