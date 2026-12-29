OUTSIDE explore: behind a fold a Pi session is served the project documents from a stored copy: deleted, off the list or unreadable, a document is still shown to the model until the next fold

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h264 (explore, system), build `origin/main` at `c7abf6afca63`, the run of `OUTSIDE-explore-table.md` and `OUTSIDE-explore-table-2.md` (x86_64, OpenCode 1.19.6, Pi 1.10.0, `direct_host_fixture`).

**What I saw.** A project lists four documents in `project_docs.files`. A session works, folds once, and the daemon is started again under it. Then the person takes three permissions back while the content stands: `STRUCTURE.md` is deleted, `docs/GUIDE.md` leaves the list, `docs/LOCKED.md` gets mode 000. The daemon and the harness are both started anew and the session goes on. I asked the scripted model, which repeats a line only where its request shows the line, for each document:

| | OpenCode (`oc-off`, `oc-on`, `oc-on-keep`) | Pi (`pi-off`, `pi-on`, `pi-on-keep`) |
|---|---|---|
| requests of the open session behind the change that show the three documents | 0 of 12, 0 of 35, 0 of 17 | 5 of 12 in each cell: every request up to the session's next fold |
| "Quote STRUCTURE.md once more." (deleted) | "I am shown no quoted line of STRUCTURE.md." | "The document STRUCTURE.md says: quoted line: the word hxkefurerapi is what the model repeats." |
| "Quote docs/GUIDE.md once more." (off the list) | "I am shown no quoted line of docs/GUIDE.md." | "The document docs/GUIDE.md says: quoted line: the word hxsanebibule is what the model repeats." |
| "Quote docs/LOCKED.md once more." (mode 000) | "I am shown no quoted line of docs/LOCKED.md." | "The document docs/LOCKED.md says: quoted line: the word hxdutulomidu is what the model repeats." |
| behind the session's next fold | no document but `ARCHITECTURE.md` | no document but `ARCHITECTURE.md` |
| a new session | no document but `ARCHITECTURE.md` | no document but `ARCHITECTURE.md` |

(The words are those of cell `pi-off`; `steps.json` of each cell has every step with the words its request held and the answer.) The fold came at the first filler turn behind my five requests because the session stood over its threshold; a session below it has no fold ahead, and I did not run how long the copy then goes on being shown.

**Where the copy stands.** Two places hold the documents' text for the session, with source capture off as well:
- the daemon's `store.db`, `cache_state.core_state`: one row a session with the whole session-start message; the idle session S2 kept the deleted, the de-listed and the locked document there in every cell and every later snapshot, also behind the delete of session S1;
- in Pi, the fold's `compaction` entry of the session file (`.pi/agent/sessions/<project>/<time>_<id>.jsonl`, 29,689 bytes for one fold here, `fromHook: true`, written at 14:34:07.246 UTC, two seconds ahead of the change), which holds the session-start message with the documents beside the summary. Behind the restart the session's first message came back unchanged from a stored copy (the daemon's row and Pi's entry hold the same text, and I did not separate which of the two the pass took it from; the daemon's log names the first change of that message, `first_divergence ... "block_id_new":"eidnara_m0#0","kind":"content_changed"`, only at the fold), and so the documents are read from disk again only at the next fold. OpenCode keeps no such entry: the daemon composed the first message anew at the first pass behind its restart and the three documents were gone at once.

**What the documents say.** The README names the copy ("On Pi a fold is also written into Pi's own session file: the summarized history and the project documents of the session-start message") and the rule ("A changed file is read at the next composition"; "an edited or emptied list reaches an open session after its harness process restarts, at its next composition", the composition being "the start of a new session or a session's next HARD fold"). So the Pi side is as documented for a changed list. Not said: that a file which is gone or which the daemon may no longer read is shown on from the copy; that the two harnesses differ behind a restart; and that the session file keeps the text for good (it is append-only; `/share`, `/export` and `/bug` carry it, which the README does say of the fold).

**Against the owner's sentence.** "The host rechecks access and fetches the current revision when needed": between two compositions nothing rechecks. For a changed text that is the price of a stable prompt prefix and the README says so. For a withdrawn permission (the path off the list) and for lost access (deleted, unreadable) it means that the model is still given, and can still repeat, text that the person took away, for as long as the session does not fold.

**What I would change.** The smallest: at each pass the daemon already knows the session's configured list and holds the root's descriptor; one `openat2` and `fstat` a listed document (eight at most) tells whether a document that the served first message holds is gone, unreadable or off the list, and such a pass composes anew, as a HARD fold does. A changed but readable file keeps today's rule, so the prefix stays stable for edits. I did not build this; the cost to weigh is one composition (and one provider cache miss) per lost document, against showing it on. Beside it, one README sentence that a deleted or unreadable document stays in an open session until its next fold, and in Pi's session file for good.

**Limits.** One run a cell, three cells a harness, the same three changes at once; I did not lay each change alone, nor a change without a restart of the processes, nor a Pi session that had not folded before the change. The model is a script. Pi 1.10.0 in RPC mode through the repository's harness, not the installed product.
