OUTSIDE use: table of cells, part 2 of 2 (what is said when she asks, the rows that are no finding of their own, the statement case by case, and the limits)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h713 (use, usability; for the source's statement O5.5). Build, rig, walk and the names of the cells stand in part 1 (`OUTSIDE-use-table-1`). Records: `outside/h713/records/` on the branch `eid-outside/eid-1/outside-h713-usability`.

### C. What is said when she asks

| # | Sentence (README line at the tip) | Cell | What the run showed, word for word | Reading |
|---|---|---|---|---|
| C1 | "`/eidnara-status` says whether capture is on, off or refused for this session, how many messages wait and since when; a long one counts as several there." (997-998) | every cell, in sessions 2, 3 and 4 | "**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. No name is in force, so it is kept for the project, and any session of the project can be given it. 4 messages wait to be read for memory, the oldest since Jan 2, 2027, 12:36 PM. A long one counts as several. One that has waited more than seven days can be dropped once you have worked in this project with this harness for an hour." | kept, in Pi and in OpenCode |
| C2 | the same, where a message rests | `Pi:misquote:back:more=3:gap=6`, `OpenCode:misquote:back:more=3:gap=6` | the same, and: "Of the messages of all projects on this data root, 1 rests after failed tries until Jan 2, 2027, 6:53 PM; a long one counts as several. Only the harness or the host that a message came from tries it again, in its project and while capture is on." | kept, and more than the README says. It is the one place that tells the rest and its hour, and she has to ask for it |
| C3 | the same, under a provider's fault | `OpenCode:fault:obs=330`, `Pi:fault` | the count and the date alone ("4 messages wait […]"); no word that a call failed, how often, or why | kept; row R6 |
| C4 | "The status, `eidnara doctor` and setup say that turns wait, and name that key where it is the cause." (972-973) | `Pi:misquote:back:more=2:gap=6:obs=8`, `OpenCode:misquote:back:more=2:gap=6:obs=8` | status: as C1. `eidnara doctor --harness pi`, while the correction rests: "Daemon storage is not checked for an explicit connection (host.connection_file)." and "Summary: PASS 7 / WARN 0 / FAIL 0 … Doctor complete". `eidnara doctor` with no `--harness`: "OpenCode and Pi are both installed, and with no terminal nobody can say which one to diagnose. Nothing was done. Name it with --harness opencode or --harness pi." (status 1). Setup: not run | status kept; doctor not reached: the rig names its daemon by `host.connection_file`, and doctor then reads no queue. A person whose file names one daemon gets no word of the queue from doctor |
| C5 | "`eidnara projects` shows up to 256 projects of your data root, with their memory counts and what waits in each" (1013-1014) | `Pi:misquote:back:more=3:gap=6`, `Pi:fault:back:more=3:gap=6`, `Pi:misquote:more=2:gap=6:rounds=6:rr:obs=130` | "<the project's path>  directory: here  memories stored: 1  waiting: 1 (Pi)"; under the fault "waiting: 10 (Pi)"; behind the giving up "memories stored: 1  waiting: none" | kept. A message that rests or failed counts as waiting, with no word of either; the one given up is counted nowhere here |
| C6 | the agent's `eidnara_search` for "temporary file prefix" in session 3 | `Pi:misquote:back:more=3:gap=6`, `Pi:fault`, `OpenCode:fault:obs=330` | "Found 1 result for \"temporary file prefix\": [1] [memory] score=1.00 id=mem_… category=PROJECT_RULES match=lexical  User stated: Name every temporary file with the prefix zq17." No line says that a message of the project waits or rests | neither found nor told. The two lines above the result ("the daemon's ranking is off for this session", "Memory freshness cannot be judged because no consumer is registered") are the fixture daemon's, which has no search files; the result row is the store's |

### R. Rows that are no finding of their own

- **R1. "What still waits is tried again" says not when.** An open session tries again at her next turn alone. `Pi:fault:heal=10:obs=240`: 232 s of a serving provider, 0 tries, status line `Memory capture: unconfirmed` throughout. `OpenCode:denied:heal=10:obs=240`: 240 s, 0 tries. `OpenCode:fault:obs=330`: 194 s behind the second failed call with the row's try 69 s overdue, 0 tries. So a fault of half a second at the moment of typing leaves the correction unread until she types again or opens a session, and the first request of that next session does not wait for it (A1). Smallest change: a drain once the row's retry time has passed while its session is open.
- **R2. The notice in her next session says "your last messages".** In session 3 of `Pi:fault` and `Pi:denied:more=3:gap=6` the unread messages are the correction of the earlier session and her one question. "Eidnara could not read your last messages for memory" reads as the question alone. Smallest change: where the queue holds messages of earlier sessions, say "messages of this project, also of earlier sessions".
- **R3. Two counts for three failed tries.** `Pi:misquote:back:more=3:gap=6`: the row has `attempts 3, failures 3`; `/eidnara-status` says "Answers among them that Eidnara could not use: 2".
- **R4. The number of the giving up is the first one.** `Pi:noanswer:more=2:gap=6:rounds=6:rr:obs=130`: the notice said 1 at 818.4 s; five more rows were given up behind it in the same minutes; the status said 6. The README's line 977 says that the number is shown once.
- **R5. A close while OpenCode waits to ask again.** `OpenCode:fault:back:obs=10:rounds=9`: seven of the ten sessions that she closed while OpenCode still asked each took one try of the row, which stood at `attempts 7` with `failures 0` and no `last_error`; its next try moved out to 63 s; nothing was given up. The README's lines 2911 to 2913 say that such an end "costs the message a try"; whether that is one of the nine the run cannot say, since the count that gives up (`failures`) stayed 0.
- **R6. The status under a provider's fault has no cause.** Pi's notice names it ("the provider refused the key"); the status, which is all that OpenCode's user has in those minutes, does not.
- **R7. Ninety seconds of nothing under a slow reader.** `Pi:slow:back:obs=200`: from the typing to 90.1 s the status line `eidnara-capture` is empty, neither `pending` nor `unconfirmed`; then the notice. `OpenCode:slow:back:obs=200`: failed calls counted at 90 and 181 s.
- **R8. A provider's fault and a refused answer rest differently, and only one is lifted.** Three faults of the provider: 1,794 s, and the next opening read the rows at once where the provider answered (`Pi:fault:back:more=3:gap=6`). Three refused answers: 21,593 s, and a reader that read 12 other messages well in sessions 3 and 4 lifted nothing.
- **R9. A daemon started anew ends the rest.** `Pi:misquote:more=3:gap=6:rounds=7:rr:obs=5`: the fourth, fifth and sixth failed try of the correction at 28.3, 43.3 and 66.0 s, each behind a new start, where the rest alone would have held the fourth for six hours. The README's line 992 says "up to six hours"; the store's comment says why (`crates/memory-store/src/memory_capture.rs:58-59`).

### The statement, case by case

"A correction that a person typed and that is not yet read for memory is found by her next session, or her waiting is told to her."

| Case | Found by her next session | Her waiting told unasked | Cells |
|---|---|---|---|
| a provider's fault that goes on, Pi | no | yes, 0.2 to 0.3 s behind each opening, by the notice and `Memory capture: unconfirmed` | `Pi:fault`, `Pi:denied:more=3:gap=6` |
| a provider's fault that goes on, OpenCode | no | no: at its own terminal 0 toasts in sessions of 202, 48 and 6 s; the count behind the notice stood at 2, 0 and 0 | `Term:fault:obs=200`, `OpenCode:fault:obs=330`; finding `…opencode-third-failure-does-not-come` |
| a refused key that goes on, OpenCode | no | in the session of the correction only where she types two more turns; else 9.5 s behind the opening of her next session, behind its first two requests | `Term:denied:obs=40`, `Term:denied:more=3:gap=6:obs=15` |
| a fault that has ended, Pi and OpenCode | by the second request, not the first | no | A1, A2, A6; h700's finding, named |
| a fault of seconds, her session left open | no, for as long as she types nothing | Pi: the first notice and `unconfirmed`; nothing says that the provider is back and nothing is tried | R1 |
| the model's answer refused three times, Pi | no, for six hours | `Memory capture: pending`, two words | finding `…unusable-answer-rests-unsaid` |
| the same, OpenCode | no, for six hours | no: 0 toasts at its own terminal, and it has no status line | `Term:misquote:back:more=3:gap=6:obs=15`; the same finding |
| the model's answer refused nine times, Pi | never: the correction is given up | once, a count and a date, with advice on the key | finding `…ninth-misquotation-loses-the-correction` |

### Limits

- One run of each cell, on a debug build; times are of this host and a scripted model that answers in milliseconds. The six hours' rest behind three refused answers came in 11 of 11 cells that reached three (Pi 7, OpenCode 4); the notice of a failed reading was missing in Pi in all 8 cells with a refused answer.
- No real model: whether and how often a real summarizer model misquotes, refuses or answers in another form is not shown. The faults are made by the seat's script in the repository's scripted peer.
- OpenCode's own terminal was attached in the five `Term` cells alone. They ran on the daemon of the first prototype (`e76579e149`), whose one change acts on an answer that it refuses: the three cells with a refused key or a provider's fault met no such answer, and the two with a misquoting reader ran with the tip's plugin, which does not read the new field. The server-only cells of the same faults, on the tip's build, show the same counts; the other OpenCode cells are its server, where no toast can come, and show the queue and the counts. In a `Term` cell the walk types through the terminal's server into a session of its own making, which is not the one on the screen: `/eidnara-status` there answers a toast "/eidnara-status was answered, but its text could not be shown in a terminal", and its text was read from the command's answer.
- The search's header lines are the fixture daemon's; the ranked search of an install was not run.
- `eidnara doctor` was not reached for the queue (C4). `eidnara setup` was not run.
- No run waited four days or six hours or moved a clock; the end of a rest was reached by a daemon started anew alone.
- One project, no `principal`, one harness a cell; the correction typed as a plain sentence of its own.
- Not the road of the README's Install block: no payload, no `inputs:fetch`; the product's parts were built from the checkout and started by the rig.
