OUTSIDE use: on the default branch, archived, then deleted, then restored: the delete says done, `show` reads 0, and 4 of 4 sentences typed before the delete are memories once their sessions go on; at the head of ticket #2270's branch 0 of 2

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h342 (use, usability), x86_64, build of the default branch at f5f554ed3 installed by the README's Install block, Pi 1.12.0, OpenCode 1.19.6, scripted model. Project `alpha` on a data root with a neighbour; a Pi and an OpenCode session of alpha open throughout. This is the order in which an operator winds a workspace down: take it out of use first, delete later, and give the path back to whoever uses it next.

**Where the campaign stands on this: closed by ticket #2270's branch, as far as one replay shows.** The open branch `eid/eid-1/2270-intake-under-archive` (head 96044ef09) keeps what is typed under an archive from being read later. The same replay against a build of that head (15:58 UTC, `replay-2270.log` beside `walk.log`, part R5): archived, zq1e1 and zq1e2 typed, delete `pending` then `done`, `show` `"memories":0,"state":"archived"`, restore, zq1e3 and zq1e4 typed: `show` read `"memories":2`, and the next session's block held zq1e3 and zq1e4 alone. 0 of 2 there against 4 of 4 on the default branch. What follows describes the default branch at f5f554ed3.

**What the documents say.** README, "Deleting one project's memory": the delete "erases every memory of one workspace [...]. It also deletes the statements and the waiting messages that are kept under a name [...]. The delete also removes the messages that it finds waiting to be read for new memories. Close the project's harness sessions first: a session that runs goes on saving." The contract: an archived workspace takes "an erase and a delete [...] as any other".

**What ran** (15:37 UTC, `alpha` holding 0 memories at the start).

1. `eidnara-host workspace archive --workspace any --directory $S/w/alpha --operator ops-h342`: archived.
2. In the open Pi session "We always keep alpha secrets out of logs zq1e1.", in the open OpenCode session "We always expire alpha tokens daily zq1e2.". Both answered; nothing stored, as an archive has it.
3. `eidnara-host workspace delete-memory --workspace any --directory $S/w/alpha --operator ops-h342`: `{"joined":[],"state":"done"}`, exit 0, at its first run. `workspace show`: `{"memories":0,"kept_for_one_person":0,"state":"archived","operator":"ops-h342","at":"2026-12-30T15:37:20Z",...}`.
4. `eidnara-host workspace restore --workspace any --directory $S/w/alpha --operator ops-h342`: open.
5. One new sentence in each of the two sessions (zq1e3, zq1e4), 10 s.
6. `workspace show`: `"memories":4`. A new session's block (751 bytes) holds zq1e1 and zq1e2 beside zq1e3 and zq1e4.

So the delete answered `done` and the count read 0, while two sentences that were typed before it stood where the delete does not look: the daemon queues nothing for an archived project, so there was no waiting message to take, and each session's plugin offered its sentences at its first turn behind the restore (the mechanism is in `OUTSIDE-use-typed-while-archived-becomes-memory.md`). The README's warning is of a session that "goes on saving" what is said from then on; here what was said before the delete is saved after it.

Without an archive in front the delete did take what was under way: with a request of each session at the model when the delete came, both typed sentences were cleared as waiting messages (`last_error` "project_deleted"), and with a capture at the model its answer stored nothing (acts 5.1 and 5.5 of the walk).

**Where it stands.** The delete clears `store.memory_capture_jobs` of the project (`docs/host-wire-protocol.md` section 7.17) and has no word for a session's messages that were never queued; section 7.20 keeps an archived project's messages out of the queue.

**What I would change.** The first remedy of the other finding closes this one too: where an archive, a restore or a delete moves the point from which each session of the project is read, nothing typed before a delete can be stored behind it. Short of that, the README's delete section says: "Where the workspace was archived when its people typed, the delete does not take those messages: they are read once a session goes on behind the restore. Change your user file once before that, or delete again behind it."

**Limits.** One host, one run, two sentences. Records: `walk.log` (act 5.10; acts 5.1, 5.5 and 5.9 for the cases without an archive) in `~/research/outside/` and under `outside/h342/out/` on the branch `eid-outside/eid-1/outside-h342-usability`.

**Replay.** Walked once more on a fresh data root (15:46 UTC, `replay.log` beside `walk.log`, part R5), this time with 4 memories stored when the delete came: the delete answered `pending`, then `done`; `show` read `"memories":0,"state":"archived"`; behind the restore and one turn of each session `"memories":4`, the block holding zq1e1 and zq1e2 from before the delete. With it, 4 of 4.
