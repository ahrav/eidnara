OUTSIDE use: table 2 of 2, way by what the product then shows and sends (a new session's block, the search, the list, `show`, the status, the models), the counts, and the three sentences the README owes

## What I need

Nothing. This is an outside seat's result table for the lead (part 2; part 1 is `OUTSIDE-use-table-1.md`).

## What I have

Same build, install, persons and sentences as part 1. Behind each way a new session was opened (pair 1, `rig/sess.ts`): its first request as the scripted model received it (the `<project-memory>` block), one `eidnara_search` a sentence asked by the sentence's ordinary thing ("linter profile before a merge", never the made-up word), every page of `/eidnara-memory-mark list`, `/eidnara-status`. "Reading" is what the harness's reading of new messages for memory was sent as `existing_memories` in that session (`rig/modelsaw.ts`). yes = the way's sentence is there; no = it is not. Pi / OpenCode gave the same answer in every cell unless two are written.

| # | Way (sentence) | New session's block | `eidnara_search` | List | `show <id>` / search by id | Status | Reading | README |
|---|---|---|---|---|---|---|---|---|
| 0 | none (01..18 / 21..38) | yes, 18 of 18 | yes, 18 of 18 | yes, 18 | yes | "Memories: 18" (Pi) | yes, 18 | – |
| 1 | `drop-waiting` (19, 20 / 39, 40) | no | no | no | – | before: "85 / 95 messages wait to be read for memory…"; behind: no such line | no; the session opened again and typed in twice (pair 3): 2 readings, neither sentence sent, no memory made | **said**, all cells |
| 2 | `mark_stale` (01 / 21) | no | by words: no; by its id: yes, `trust=[labeled]` | yes ("stale, not in block") | yes | Pi: "Memories: 16 (1 marked stale)" | **yes**: still sent to the provider with each reading | block, list: **said**. Reading: the command's own answer says it ("the model that reads your messages for memory can still be given it"); the README does not |
| 3 | `explicit_reject` (02 / 22) | no | no, also by id | no | "No memory of … has "mem_…"" | – | no | **said** ("no read shows the memory") |
| 4 | `quarantine` (03 / 23) | no | no, also by id | no | the same | – | no | **said** |
| 5 | `erase-record` (05 / 25) | no | no, also by id | no | "No memory of … has "mem_…". A rejected memory is not listed, and one that a correction replaced can be missing as well." | – | no | **said**; the answer of `show` names two causes that are not the person's |
| 6 | a session deleted in the harness (09..12 / 29..32) | **yes**, all four | yes | yes | yes | – | yes | **said** ("leaves saved project statements"; Pi: "What stays: the memories made of what you typed") |
| 6f | Pi: the session that named a file deleted and forgotten (41, pair 3) | **yes**: `docs/qvx41zed-notes.md (the agent used it in 1 earlier session…)` | – | – | – | – | – | **said** ("the paths of files that the session used" stay) |
| 7 | `memory.auto_inject.enabled: false` (13, 14 / 33, 34) | no block at all | yes | yes, marked "block" | yes | "Capture is on" | yes | **said** |
| 8 | `memory.enabled: false` | no | tool answers "Memory is disabled by configuration (memory.enabled = false in your own file …)" | "Eidnara Memory: Unavailable … (disabled)" | – | Pi: "Memory is off (memory.enabled = false in your own file eidnara.jsonc)…"; OpenCode: "Automatic capture is off…" | none | **said** |
| 9 | `"enabled": false` | no | no Eidnara tool is offered | Pi: **the typed `/eidnara-memory-mark list` and `/eidnara-status` went to the model as messages** (3 requests held them), no notice. OpenCode: `{"name":"UnknownError","data":{"message":"Unexpected server error. Check server logs for details."…}}` | – | the same | none | off: **said**. What a command typed then does: **unsaid** |
| 10 | the file put back (7 to 9 undone) | yes, as before | yes | yes | – | – | yes | **said** |
| 11 | `delete-memory` (all) | no | no | "…has no memory to list." | – | "Capture is on" | none | **said** |
| 11f | `delete-memory`, the named file (41) | **no** | – | – | – | – | – | two README sentences disagree (finding) |
| 12 | "Removing what Eidnara stored" | no | no | none | – | – | none; "the next session begins to store again" held | **said** |

Also read behind the ways: Eidnara's summarizer (a new session filled to a fold behind rows 2 to 5, pair 4) was sent 04, 06..18 outside its new messages, so none of the stale, rejected, quarantined or erased ones (from a record the rig cut to its first bytes, so "none seen", not "none sent"). `opencode export` of a session that was shown the block and searched held the erased sentence 8 times, in its search answers (OpenCode's own transcript; **said**). The README's one way to take a named file out of a later session, the file itself gone from the disk, held as worded (pair 3): with `docs/qvx41zed-notes.md` moved away a new session's block had no line for it, the path stayed as text in the kernel store's log and four artifact files, and with the file back the line was back (**said**).

**The counts the bet asked for.**

- Places where the words outlive what the README says: **2 as text** (OpenCode's `opencode.db` behind every way but the last, named under the last way alone and with no cure; the Memory Store behind `opencode session delete` at a shell) and **2 as a digest** (the kernel store, with source capture on, behind a drop and behind an erase with its cure).
- Ways whose README wording cannot be followed: **2**. The erase's cure ("deleting that session removes that history") names sessions that no command names, and `show` no longer knows the id behind the erase. And every wait: the README names seven days, 30 days and six hours, and a person can neither see a date at which a kept text goes nor shorten the wait; this seat could not pass one either (below). One more sentence is wrong and harmless: line 73, the named file's path (finding).
- Ways after which a new session is still given the sentence: **0 against the README's word**; 2 with it (a deleted session leaves its statements, row 6; a forgotten Pi session leaves the paths of its files, row 6f). One way keeps sending the sentence to the provider, not to a session: `mark_stale` (row 2).

**The three worst, and the sentence the README owes for each.**

1. `OUTSIDE-use-opencode-db-keeps-readings.md`. Owed in "Erasing one memory", and by a link from "Deleting one project's memory", the marks, the drop and line 241: "In OpenCode each reading of your messages for memory ran in a session of OpenCode's own that Eidnara deleted. OpenCode's `opencode/opencode.db` keeps its text, your message, every memory it was compared with and its answer, in pages that a delete frees and does not clear. No command of Eidnara's reaches them. With OpenCode closed, `sqlite3 ~/.local/share/opencode/opencode.db 'PRAGMA wal_checkpoint(TRUNCATE); VACUUM;'` clears them."
2. `OUTSIDE-use-shell-delete-leaves-rows.md`. Owed beside line 241: "`opencode session delete` at a shell deletes the session in OpenCode alone: its summaries and messages stay in Eidnara's store until OpenCode next runs in that folder with the plugin, and go then."
3. `OUTSIDE-use-shown-sessions-unnamed.md`. Owed in "Erasing one memory": "No command names the sessions that were shown a memory: they are every session of the project that began between its capture and its erase. Run `/eidnara-memory-mark show <id>` before you erase; it answers for no erased id, and it names the session the memory came from and none that was shown it."

**Limits.** One run a cell on one host; a scripted model whose extractor and summary keep every marked sentence, so a real model's paraphrase is not covered; sentences typed alone as plain rules. No wait was passed: the build reads the host's clock and has no setting for it, `eidnara-host start` gives the daemon an environment of `HOME` and `EIDNARA_CHECKED_GENERATION_START` (read from `/proc/<pid>/environ` by name), so a clock preloaded into the harness (`rig/clockshim.c`, +32 days, which Node.js and Bun took) did not reach it (`eidnara daemon status` under it: "sampled 32 d ago"), and this seat may not move the host's clock. So the cells "behind seven days", "behind 30 days" and "behind six hours" are not established for any way. No search file stood on this install, so the erase's `search_projection` cause and the place "search files" are untested. Memory review, subagents, forks, `/undo` and a principal's name were not run.
