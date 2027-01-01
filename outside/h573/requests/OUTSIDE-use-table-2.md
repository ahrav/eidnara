OUTSIDE use: table 2, "the file I listed": a file and a message of the same bytes, mistakes at the recipe, OpenCode, sizes, and the statement clause by clause (seat h573, for O3.5)

## What I need

Nothing. This is the second part of an outside seat's result table for the lead; the first part, `OUTSIDE-use-table-1.md`, gives the build, the rig and the verdict words.

## What I have

### D. Person p4, Pi: a listed file and a typed message with the same bytes, in one project (two files X and Y, each typed whole as one message in a session of its own)

| # | what I did | what I saw | verdict |
|---|---|---|---|
| D1 | the two sessions | for each digest 1 object and 2 live rows: the file's (`canonical`, no deadline) and the message's (`harness_capture`, `retain_until` 30 days on); each memory reads `"citation":"cited"` with the message's evidence id | holds (O3.5: identical bytes, a row a holder) |
| D2 | file X deleted, a new session with a message | the file's row ended; the message's row live; the object stands | holds |
| D3 | both sessions deleted in Pi and forgotten | "Deleted: 1." twice; the two cited message rows live; file Y's row live; both objects stand | holds (README: "but for one that a memory cites"; the twin keeps its object) |
| D4 | daemon 31 days on (past both messages' `retain_until`) | the two cited message rows live, both objects stand; the control, an uncited tool result of another session with a deadline one minute later, `ended=38 at=2027-02-01T17:45` by the sweep | holds (O3.5: expiry during citation) |
| D5 | `workspace erase-record` of memory X, the daemon 31 days on | `{"joined":[],"state":"done"}`, exit 0, first run; the cited message's row ended; object X gone; rows and object of Y as before; digest X 8 times in `kernel.sqlite` | holds (an end follows the row, not the digest) |

### E. Person p5, Pi: the recipe's first step done wrongly, a name in force, and a session left open

| # | what I did | what I saw | verdict |
|---|---|---|---|
| E1 | `"project_docs": {"files": []}` written into the project's file, a new session with a message | the block still holds the file, the row live, the session tells nothing; `eidnara doctor --harness pi`: "WARN [project config] Ignoring project_docs from project config" | holds (user-only), told by doctor alone |
| E2 | `"files": null` in the user file, a new session with a message | block and row as before, the session tells nothing; doctor: "WARN [merged config] "project_docs": invalid nested field(s) "files", using defaults for those." | holds ("A list that Eidnara refuses ... ends no copy"), told by doctor alone |
| E3 | the list emptied rightly, `"principal": "alice"` in force, 2 new sessions with a message | the block leaves; the row `ended=live` both times; nothing told | holds ("that names no person"); for a person who named herself, as the README advises, the recipe does nothing until the name is taken out, and no surface says so |
| E4 | the name taken out, 1 new session with a message | the row ended | holds |
| E5 | a Pi session held open across the recipe and the switch's turning off, then 19 turns of 48 KB each in it, one fold at turn 17 | each request of the open session carries the file (19 of 19); no row stored anew | holds ("stays in an open session until that session's next composition"); the README's "can store a file again" did not happen in this run |
| E6 | the hand-over's first two steps with a copy live: `workspace archive`, `workspace export` | export `"state":"written"`; the file holds the listed file's word 0 times and its digest 0 times | holds: the hand-over's file carries no listed file |
| E7 | the workspace archived, the list emptied, the switch on, 2 new sessions with a message | the row `ended=live` both times; the status says "Automatic capture is off", nothing of the archive or of the file; after `workspace restore` 1 new session with a message ends it | stops: an archived workspace counts as memory off, so the recipe does nothing there, and the recipe does not say so |
| E8 | a typed message that no memory cites, its session deleted in Pi and forgotten, with a poll of its object every 0.2 s | the session's retirement committed at 18:05:56.372 (`source-session-retire`, by `rig/ended-at.ts`); the object absent at 18:05:56.587 | the figure for "a deleted session's" texts on a standard installation: 0.2 s; a listed file's: 14 days (A9) |
| E9 | the recipe with the daemon stopped first (`eidnara daemon stop`, as behind a restart of the machine): the list emptied, one new Pi, one session, one message | no notice, the message answered, the row ended in that session | holds on a data root that has started before (the first session of a new data root is A1) |
| E10 | the recipe with Pi's own `/new` in place of a new Pi: one Pi process, the list emptied while it runs, `new_session`, "Hello." | the new session's request carries no block and the row ended with it (request 18:11:26.628, the row's end 18:11:26.634) | wastes a step for the removal itself: in Pi a new session in the open Pi is enough; what the step does guard against is a session that stays open (E5) |

### F. Person o1, OpenCode 1.19.6, one project

| # | what I did | what I saw | verdict |
|---|---|---|---|
| F1 | first session, second session | first: no block, no object; second: block, 1 object, 1 live row | as A1, A2 |
| F2 | a session started in a folder below the checkout's root that has an `ARCHITECTURE.md` of its own | the block holds the root's file; the folder's file has 0 rows | holds ("paths relative to the project root") |
| F3 | file deleted, a new server, a new session with a message | row ended; the object stands | as A5, A6 |
| F4 | daemon 14 days on | the object gone; Memory Store holds the sentence 2 times | as A9 |
| F5 | the file put back and stored anew; the list emptied while one OpenCode server runs; a new session of the same server, "Hello." | the new session's request carries no block, and the row ended | as E10: a new session in the running server is enough |

### G. Person p7, Pi: the paragraph's sentences on size

| # | what I did | what I saw | verdict |
|---|---|---|---|
| G1 | a listed file of 96,636 bytes from the start, a second session | the request carries it (its word 1,401 times); 0 rows in the Kernel | holds ("of at most 64 KiB") |
| G2 | a second listed file of 38 bytes, stored; then grown to 75,939 bytes, a new session | the old text's row `ended=live`, the new text 0 rows; the block leaves the grown file out (the two files pass the block's 128 KiB) | holds ("keeps its last copy"): the store holds a text that the project no longer has, with no end while the file is listed |
| G3 | the grown file taken off the list, a new session with a message | the row ended | holds ("until you take it off the list") |

### The statement O3.5, clause by clause, as these runs bear on it

- **Expiry during citation.** For: D4 (a cited typed message 31 days on, with an uncited control that the sweep ended). For a listed file the clause has no expiry ("however old"); its counterpart, "but not where a memory cites it", I could not reach: memory capture cites blocks of messages alone (`crates/daemon/src/memory_capture/cite.rs`), and the standing test plants the citation by a Kernel commit of its own (`source_capture_tests.rs`, `cite`). No run of mine shows for or against it.
- **Deletion followed by a rebuild.** For: C4 (the rebuilt search family holds no byte of an ended listed file, and its digest in the one table that #2025 names). Against the person's reading, not the statement's: C3 (until a rebuild the search file keeps the whole text, and the recipe brings no rebuild) and A6 to A9 (the object's 14 days).
- **Identical bytes held under independent grants.** For: B1 to B5 (two projects), D1 to D5 (a file and a message in one project). In no run did a holder lose its object, its row or its block through the other's end. I found no case in which the statement was not met.

### Sentences of the documents that a run contradicts

1. README, Configuration: "Its bytes can lie on the disk for some weeks more, as those of a deleted session can." Runs A7 and E8: a deleted session's text was gone 0.2 s behind the delete's commit, as the README's own section on deleting a Pi session says ("at one of the daemon's next maintenance passes, which run every 30 seconds"); the listed file's stood for 14 days (A8, A9).
2. README, Configuration: "`source_capture.enabled` stores ... the project documents for later lookups". Runs A4 and C2: the agent's search finds no word of them, and the schema names as readers three switches that are off by default.
3. README, "Deleting one project's memory", "A delete does not reach what an erase does not reach, but for four things ... It leaves the project's sessions, their histories and summaries, the project's notes, the source messages of its sessions ... and the record of which memories each session was shown": the list is given as whole and leaves out the kept copy of a listed file, which run B4 shows a delete leaves beside `done`. (An omission, not a false word.)

### What a pass leaves unestablished

Sizes of 38 to 72 bytes a file but for the two of row G; one run a row unless the row says two; two harnesses, Pi for all and OpenCode for five rows; no memory review, no contradiction candidates, no verifier; no file with a secret; the hand-over's import not walked (its export is row E6); how long a daemon that is never restarted keeps the projection's hold (C3) not measured.
