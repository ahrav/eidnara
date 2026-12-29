OUTSIDE explore: a session that is open when a path leaves `project_docs.files` shows the document for as long as its route is open, behind every fold (tip: 47 of 47 requests behind the edit, 16 compositions); the sentence planned for K1 says "until its next composition"

## What I need

Nothing. This is an outside seat's finding for the lead. It corrects one case of the sentence that the ruling on `OUTSIDE-explore-pi-shows-a-document-that-is-gone.md` takes into the README of K1: "a document that is gone, unreadable or off the list stays in an open session until its next composition". For a document that is gone or unreadable my runs hold that. For one that is off the list they do not, where no process starts anew.

## What I have

Seat h264 (explore, system), x86_64, OpenCode 1.19.6 over `direct_host_fixture` of the tip `c7abf6afca63`, a scripted model. The walk is `outside/h264/rig/walk-two-lists.test.ts` on my branch, run from `packages/e2e-tests` as `EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=<the tip's fixture> H264_ROUNDS=10 bun test ../../outside/h264/rig/walk-two-lists.test.ts` (one run of 10 rounds, 94 turns, 18 s; two runs of 3 rounds with equal tables).

**What I saw.** Session S1 opens under a list of four documents and takes two turns. The daemon's user file is rewritten with `docs/GUIDE.md` off the list; the daemon, OpenCode and S1 go on. A second session S2 opens behind the edit. Then both are filled until they fold, ten rounds each.

| | S1, open ahead of the edit | S2, opened behind it |
|---|---|---|
| requests whose first message holds the document's text | 49 of 49 (47 of them behind the edit) | 0 of 45 |
| passes that composed behind the edit | 16 | 15 |

So the open session composed sixteen times behind the edit, each time read the list it had opened with, and showed the document every time. In my earlier walks the list changed together with a restart of the daemon and the harness (`OUTSIDE-explore-table-2.md`), and there the session's route was bound anew and took the new list at its next composition; that is the case the planned sentence describes.

**Where it stands.** A route loads its configuration at its open (`load_for_open`, `crates/daemon/src/lib.rs:6010`) and keeps it in its binding (`SessionBinding.config`, `:282`); the binding's own comment says that configuration can change while the route remains open. Each pass composes with `binding.config.project_doc_files` (`:11367`).

**What I would change.** The README's sentence, in two parts: a document that is deleted or unreadable stays in an open session until its next composition; a document that left the list stays in a session that was open ahead of the edit until that session's harness or the daemon starts anew. No code: a frozen configuration per route is the daemon's rule for every setting.

**Limits.** OpenCode alone, one document, the fixture's library; I did not run the same in Pi, and I did not look for a way by which an open route takes a new configuration short of a restart.
