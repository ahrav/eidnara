OUTSIDE use: table 2 of 2, "How long does it keep what I said?" (kinds 5 to 8, the table in short, the limits)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h187 (use, ergonomics), host x86_64, build of the default branch's tip `33c196b29`. Part 1 (`OUTSIDE-use-table-1`) holds the method, the count and kinds 1 to 4.

### Kind 5: a summary of older turns

- **Stated time:** none. README l.126-128: the oldest summaries leave the request and "They stay in the store, and the agent can look them up with `eidnara_search`"; l.192-193: "An earlier version kept a second, redacted copy of what was said beside each summary. This one keeps none, and deletes the old copies by itself in the background"; l.200: "On Pi a fold is also written into Pi's own session file". "A summary can be wrong, and you cannot change one".
- **Where stated:** README "What it does" (Context management; One local store). No surface names a time; `/eidnara-status` counts `HistorySegments`.
- **On disk at 21 days, behind maintenance and a restart:** yes, as stated. The folded OpenCode session's two rows of `history_segments` (title, content and four text columns; the scripted summarizer repeats the typed words, so `h187foldoc0` counts 2 live rows there beside 10 rows of `tags`). `chunk_transcripts` (the earlier version's second copy, D98) has 0 rows on a store this build wrote; the folded turns themselves stand whole in `tags` beside their summaries (ten rows in the Pi fold of `r18`), which the README's "This one keeps none" does not lead a person to expect (finding `OUTSIDE-use-tool-output-kept-unsaid`).
- **The way to shorten it, and whether it does:** OpenCode: delete the session. Run on the 21-day copy: `h187foldfirstoc` and `h187foldoc0` fall from 4 and 22 raw copies to 0 and 0 under `eidnara/`. Pi: none short of deleting the store (stated l.184-185). Run `r18`: a folded Pi session whose session file I then removed keeps its two rows of `history_segments` and its ten rows of `tags` (22 and 4 raw copies of `h187foldpi0` and `h187foldfirstpi`), as stated. The README also says that Pi's own session file holds the fold; in the file I removed I counted the ten typed turns and did not look for the fold.
- **Steps:** two README paragraphs; no command shows a summary's age or removes one.

### Kind 6: a note the agent wrote (`eidnara_note`)

- **Stated time:** none. README l.185-187: a dismissed note "stays in the Memory Store and can still be read with the `dismissed` or `all` filter, but not by default. The text of a session's notes also stays when that session is deleted."
- **Where stated:** README "One local store". The tool's own answers: "Saved session note #1.", "Note #2 dismissed.", and with `filter: "all"` the list shows "**#2** (dismissed): h187notedismpi002 ...".
- **On disk at 21 days, behind maintenance and a restart:** yes, as stated. `notes`: 4 rows (two dismissed among them); `changefeed`: a snapshot of each note for each change (8 rows); `tags`: the tool's answers that list the notes. The note of the OpenCode session I deleted (`h187delnoteoc001`): its `notes` row is gone, and 2 rows of `changefeed` keep its text, so the text stays where no read of the tool reaches it.
- **The way to shorten it, and whether it does:** none. Dismissing keeps the text (stated, and so on disk). Only "Removing what Eidnara stored".
- **Steps:** one README sentence. A person who looks for a command to remove a note finds none, and the README does not say that there is none.

### Kind 7: a memory the person marked stale

- **Stated time:** none. README l.62: "A stale rule leaves the block and stays listed"; l.182: "A mark can take a memory out of the block and of search and leaves its text in the store." The command on this build: "Disposition active -> stale, by mark_stale on mem_... Receipt #37."; OpenCode's ask: "mark_stale on mem_... changes what is served (active -> stale): auto_inject: visible -> hidden, auto_search: visible -> hidden, explicit_search: visible -> labeled"; the list's footer: "Take one out of the block. You confirm it first, and it stays listed here"; the list shows it as "not in block:".
- **Where stated:** README "What it does"; the command's own answers.
- **On disk at 21 days, behind maintenance and a restart:** yes, as stated: `h187stalepi` 6 raw copies in `kernel.sqlite` (4 rows of `decisions` for two rules), 8 in `store.db`.
- **The way to shorten it, and whether it does:** `erase-record`, as kind 1 (run on a stale rule: the Kernel's 3 copies to 0, 3 stay in `store.db` as its own line says).
- **Steps:** the list for the id, then the README's "Erasing one memory".

### Kind 8: a session the person deleted

- **Stated time:** none. README l.182-189: "Deleting an OpenCode session where Eidnara's plugin is on removes its session rows from Eidnara's Memory Store but leaves saved project statements. Deleting a Pi session does not notify Eidnara, so its stored messages and prompt text, including memory it was shown, stay in that store until the store is removed." "A session that you delete in OpenCode while the daemon cannot answer is deleted in Eidnara at the end of a later turn there." l.1169-1171: OpenCode's `opencode/opencode.db` and its `-wal` "can keep Eidnara's extraction prompts, including your message ... even after the sessions and Eidnara's files are removed".
- **Where stated:** README "One local store", "Removing what Eidnara stored", "Erasing one memory". At the delete itself (through OpenCode's API) OpenCode answered `true` and I saw no word of Eidnara's.
- **On disk:** OpenCode, as stated. Of the deleted sessions under `eidnara/`: 0 copies of the plain typed message (`h187delplainoc000`), 0 of the tool's output (`h187deltooloutoc001`), 0 of the prompt, and, on the 21-day copy, 0 of the messages that waited and 0 of the summaries, in rows, free pages and the write-ahead log (0 bytes behind the delete). What stays is what the README names: the rule the session stated (`h187delruleoc000`: 3 raw copies in `kernel.sqlite`, 3 in `store.db`) and the note's text (2 rows of `changefeed`). In OpenCode's own file under the same data home the plain message stands in 2 raw copies in `opencode.db` and 19 in its `-wal`, in no live row of `message` or `part`. Pi, as stated: `h187delplainpi000` stands in 1 row of `tags` in every scan, at 21 days behind maintenance and a restart as well.
- **Can a person learn from the documents alone whether a deleted session's text is gone?** Yes on the tip, for both harnesses, from one README paragraph, and the disk agrees. What the paragraph does not spell out is that "session rows" covers the tool results, the summaries and what waited (it does), and that on Pi the same holds for every kind above.
- **The way to shorten it:** on Pi none short of deleting the store.

### The table in short

| kind | stated time | where it is stated | found on disk behind that time | the way to shorten it, and whether it does | steps |
|---|---|---|---|---|---|
| 1 typed rule | none ("no expiry", "stays in the store") | README, list footer | yes at 21 days (as stated): `kernel.sqlite` `decisions`, `store.db` `tags`, `cache_state` | `erase-record`: Kernel 3 to 0, `store.db` keeps 3, as its own line says | 3 README sections, the list, a shell |
| 2 waiting message | 7 days; 30 days; "after seven it is not kept" (Pi); "can expire after seven days" (status) | README, status, Pi's notice, drop's answer | yes: in the queue at 21 and 31 days behind a restart and a later turn; behind a second turn an hour later the queue is emptied and the words stay in `tags` (0 copies where no summarizer is named) | `drop-waiting`: queue rows emptied, the 2 copies in the session's stored messages stay; OpenCode session delete: 0 | status, README |
| 3 tool's output | nothing said (30 days with source capture on) | nowhere (README for the store of sources) | yes at 21 days: `tags` `tool_result`; with source capture a file under `kernel/artifacts/objects` at day 31 | OpenCode session delete: 0; Pi: none; `eidnara_reduce`: the row stays | none |
| 4 file the agent read | path: none ("goes only when all of the store is deleted"); body: nothing said | README (path) | yes: path in `kernel.sqlite` (Pi) and `store.db`; body in `tags` `tool_result` | path: none (stated); body: as kind 3 | README (path); none (body) |
| 5 summary | none ("They stay in the store") | README | yes at 21 days (as stated): `history_segments` | OpenCode session delete: 22 and 4 copies to 0; Pi: none (the rows stay behind the session file) | README |
| 6 agent's note | none ("stays", also dismissed, also behind a session's delete) | README, the tool's list | yes (as stated): `notes`, `changefeed`, `tags` | none | README |
| 7 stale memory | none ("stays listed", "leaves its text in the store") | README, the command's answers | yes (as stated): `kernel.sqlite`, `store.db` | `erase-record`, as kind 1 | list, README |
| 8 deleted session | none (OpenCode: rows removed; Pi: stay until the store is removed) | README | OpenCode: no (0 copies under `eidnara/`), as stated; Pi: yes, as stated | Pi: none | README |

Kinds for which the product states no time at all: 7 of 8. Of these, kinds with a stated end and no time: 5; kinds of which the product states nothing: 2 (a tool's output; the body of a read file). Kinds with a stated time: 1 of 8 (the waiting message), and that time is stated in three different ways.

### Findings filed beside this table

- `OUTSIDE-use-seven-days-not-kept`: Pi says "The oldest message has waited 31 days; after seven it is not kept"; what the disk holds behind seven and behind 30 days.
- `OUTSIDE-use-drop-waiting-leaves-text`: "4 messages ... dropped", and their words stay in the session's stored messages (2 of the 4 copies for good, all 4 until the write-ahead log is written back).
- `OUTSIDE-use-tool-output-kept-unsaid`: a tool's output and a read file's body are stored under the default settings; no document says so.
- `OUTSIDE-use-source-store-30-days`: the store of sources "keeps it that long" (30 days); at day 31 the text stands in a file, and twelve typed messages are not retired at all.

### Where the tip gets it right, with the run

The typed rule, the stale mark, the note, the summary and the deleted session are each described in the README as the disk has them at 21 days behind the daemon's maintenance pass and a restart (the table scan of the restarted copy is identical to the stopped fill). The OpenCode delete leaves no byte of the session's own text under `eidnara/`. The erase says in one line what it leaves, and leaves exactly that. Neither the plugins' logs nor the daemon's log held one of the made-up words in any run.

### Limits

One project, one small fill (a few dozen typed or scripted turns), the fixture host of the tip and not the installed daemon that a plugin starts, scripted model peers in place of a provider, Pi through its RPC mode and OpenCode through its server's API and not their terminals. Ages are stamps set back in stopped copies of the Memory Store (and `retain_until` in the Kernel store for the store of sources), not lived days; a stamp that I did not move could behave otherwise in a store that really aged. `eidnara doctor` and `eidnara daemon status` were read on an empty home only. A session deleted while the daemon is down and `memory.auto_capture: false` were not run. Evidence: `~/research/outside/evidence/` on the seat's host (scans a root and a moment), `~/research/outside/lab/` (the steps), `~/research/outside/tools/` (the scans, the ageing).
