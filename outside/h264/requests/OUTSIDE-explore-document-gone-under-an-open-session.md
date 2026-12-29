OUTSIDE explore: a document deleted or locked under an open session is shown on until the session's next fold, in both harnesses, with no process started anew (10 of 10 requests)

## What I need

Nothing. This is an outside seat's finding for the lead. It completes `OUTSIDE-explore-pi-shows-a-document-that-is-gone.md`, which laid the change with a restart of the daemon and the harness alone.

## What I have

Seat h264 (explore, system), build `origin/main` at `c7abf6afca63`, x86_64, OpenCode 1.19.6 and Pi 1.10.0 over `direct_host_fixture`, source capture off, four documents in `project_docs.files` (`outside/h264/rig/walk-live.test.ts` on my branch; four runs, each once, 9 to 40 s).

**The walk.** A session asks the scripted model for `STRUCTURE.md` and `docs/LOCKED.md` (it repeats a line only where its request shows the line), in two of the four runs it then folds once. Then, with the session, the harness and the daemon all going on, `STRUCTURE.md` is deleted and `docs/LOCKED.md` gets mode 000. Ten short turns follow, the model is asked for both documents again, a fold is driven by filler turns, the model is asked a third time, and a new session is asked.

| run | of the ten short turns behind the change, requests that still show the deleted / the locked document | asked behind those turns | asked behind the next fold | asked in a new session |
|---|---|---|---|---|
| OpenCode, no fold before the change | 10 of 10 / 10 of 10 | "I am shown no quoted line of STRUCTURE.md." (the request had shrunk from 64,377 bytes at the tenth short turn to 59,748 at the eleventh turn: a fold of its own, the session having passed its threshold) | not shown | not shown |
| OpenCode, folded before the change | 1 of 10 / 1 of 10 (a fold came by itself at the second turn, the session being over its threshold) | not shown | not shown | not shown |
| Pi, no fold before the change | 10 of 10 / 10 of 10 | "The document STRUCTURE.md says: quoted line: the word hxkefurerapi is what the model repeats." and the same for `docs/LOCKED.md` | "I am shown no quoted line of STRUCTURE.md." | not shown |
| Pi, folded before the change | 10 of 10 / 10 of 10 | the model repeats both lines | not shown | not shown |

So between two compositions of the session-start message nothing looks at the file again: a document that the person deleted, or that the daemon may no longer read, stays in every request of the open session, and the model can repeat it, until the session folds or a new session begins. That is the rule the README states for a changed file ("A changed file is read at the next composition"); the table is how long it lasts for a file that is gone. In my runs the wait was ten turns or more wherever no fold happened to come; a session below its threshold has none ahead.

**Where the copy stands**: `store.db`, `cache_state.core_state`, one row a session (9,176 and 12,546 bytes for two sessions over four documents of about 2.4 KB in cell `oc-off`); in Pi also the fold's entry of the session file. Both are in the first parts of the table.

**What I would change** is in the earlier request: a look at each listed document that the served message holds (`openat2`, `fstat`), at every pass, and a composition where one is gone, unreadable or off the list. Not built.

**Limits.** One run each; the fixture daemon and a scripted model; the list itself was not edited here (an edit of `project_docs.files` reaches a session only behind a start of its harness, as the README says); capture was off, so the kernel held nothing of the documents.
