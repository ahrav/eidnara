OUTSIDE explore: two open sessions whose lists differ: under the prototype the document that one list names and the other does not is retired and captured again in turn (11 retires and 10 captures in 10 rounds, 2 kernel commits and 2 dead rows a round, no new bytes); on the tip it stays for good

## What I need

Nothing. This is an outside seat's finding for the lead. The ruling on `OUTSIDE-explore-rebuild-brings-back-a-gone-document.md` says that K1 has to answer "what you left untested, two open sessions with different lists"; this is the run for it, on the tip and on my prototype.

## What I have

Seat h264 (explore, system), x86_64, OpenCode 1.19.6 over `direct_host_fixture`, a scripted model, source capture on. Builds: the tip `c7abf6afca63` and my branch's prototype (second commit, `995d564d1`). The walk is `outside/h264/rig/walk-two-lists.test.ts` on my branch; run from `packages/e2e-tests` as `EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=<fixture> H264_ROUNDS=3 bun test ../../outside/h264/rig/walk-two-lists.test.ts`. Runs: each build with 3 rounds twice (equal tables, 38 turns, 8 s) and with 10 rounds once (94 and 88 turns, 18 s).

**How two lists come to be open at once.** A route's configuration is loaded when the route opens (`load_for_open`, `crates/daemon/src/lib.rs:6010`) and frozen in its binding (`SessionBinding.config`, `:282`, set in `bind_session`, `:5222`); each pass composes with `binding.config.project_doc_files` (`:11367`). So a session that was open before the person edited `project_docs.files` keeps the old list, and a session opened behind the edit has the new one, with no process started anew.

**The walk.** Four listed documents. Session S1 opens under the list of four and takes two turns. The daemon's user file is rewritten with `docs/GUIDE.md` (2,456 bytes) off the list while the daemon, OpenCode and S1 go on. Session S2 opens and takes two turns. Then, in rounds, S1 is filled until one of its passes composes, then S2. A pass composed (read the listed documents) at a session's first two turns and at the turns around each fold of its window, 33 of the tip's 94 turns and 30 of the prototype's 88 in the 10-round runs, and at no turn between. After each composing pass: the kernel's live document descriptors, the `canonical` evidence rows, the commits by cause.

| | tip | prototype |
|---|---|---|
| `docs/GUIDE.md` behind a composition of S1 (its list names it) | live | live: captured again where S2 had retired it |
| the same behind a composition of S2 (its list does not) | live | retired, its evidence invalidated |
| 3 rounds: retires / captures again / evidence rows of the document at the end | 0 / 0 / 1 live | 4 / 3 / 0 live and 4 invalidated |
| 10 rounds: the same | 0 / 0 / 1 live | 11 / 10 / 0 live and 11 invalidated |
| 10 rounds: kernel commits over turns | 98 over 94 (one a turn and 4) | 113 over 88 (one a turn, 4, and 21: 11 with the cause "repository document left the list" and 10 publications) |
| 10 rounds: `object_registry` rows, evidence and observation each | 190 live, 0 invalidated | 177 live, 11 invalidated |
| files under `artifacts/` at the end of 3 rounds | 33 files, 231,815 bytes | 33 files, 231,815 bytes: the document's bytes stay as one object under both |
| `publish_ms_max` of the capture, `kernel_error` | 25 to 31 ms, 0 | 24 to 28 ms, 0 |
| what the model is shown (10 rounds): requests of S1 / of S2 whose first message holds the document | not counted | 44 of 44 / 0 of 44 |

**What it says.** On the tip the document stays captured for good under a list that no longer names it, which is the finding of `OUTSIDE-explore-captured-document-has-no-end.md`. Under the prototype the kernel's state follows the session that composed last: the document is live behind each composition of the older session and gone behind each of the newer one, for as long as both are open and fold. Each round costs 2 kernel commits and leaves 2 invalidated rows (one evidence, one observation); it writes no new object (the bytes are addressed by their digest) and I saw no error and no slower publication. What the model is shown does not move with it: each session shows the documents of its own list.

**What I would change in K1.** Two ways, and I would take the second.
1. Leave it as the prototype has it and say it in the README: while an older session is open, a document that the newer list dropped is captured again whenever the older session composes. Cost as measured; the rest state is the list of whichever session composed last, so a document can stand captured for hours behind its removal from the list.
2. Let the newest load of the project's configuration decide what is captured: keep with the capture, per project, the list of the route that was bound last, and let a pass of an older route neither capture a document outside that list nor retire one inside it. The older session still shows its documents to the model (the sentence on an open session that the ruling already puts into the README), and nothing flaps. I did not build it: the binding carries no order of its load today, so it needs one field on the binding and on the capture's offer.

**Limits.** OpenCode alone; one document; the fixture's library, a summarizer that repeats its input and a scripted model; folds driven by filler turns of 2,500 characters under a window of 60,000; no Pi session and no second harness process; the 3-round runs were equal twice, the 10-round run stands once for each build.
