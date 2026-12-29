OUTSIDE explore: a session's delete that a kill cuts in two is finished by no start; where the caller does not send it again, the session's words come back as memories

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h260 (explore, fields), build of the default branch at `6b2eedd55` (release `eidnara-host`, the payload of `bun run payload:release`), host x86_64. Branch `eid-outside/eid-1/outside-h260-fields`, directory `outside-h260/`.

**Added at 13:52 UTC: read this with `OUTSIDE-explore-half-delete-opencode-road`.** That second part ran the same cut on the road the product ships (a session deleted in OpenCode, whose plugin notes the deletion and sends it again): 20 of 20 kills ended with the delete complete and no memory stored behind it. The gap below is the daemon's own and shows where the caller does not send again, as in the runs here, where the delete came over the wire from my client.

**What I saw.** `session.delete` writes two stores in order: the kernel first (it ends the session's captured messages and stamps `deleted_at` on its use records), the Memory Store second (it deletes the session's rows, its waiting capture jobs among them). A SIGKILL between the two leaves the kernel saying "deleted" and the Memory Store holding the session's record and its waiting messages. No start of the daemon finishes it. The one guard against capturing a deleted session is a list in memory that a restart empties. So behind the next start the capture worker reads the deleted session's waiting messages and stores them as memories.

**Run 1, the window is met by ordinary kills.** 445 kills of the product's daemon under load (9 lineages; OpenCode typing with source capture and `memory.auto_capture`, explicit writes, corrections, retirements and `session.delete` over the wire; driver `outside-h260/drivers/kill/lineage.ts`). Each killed root was copied, started, left 3 s, stopped cleanly and copied again; my checker read both copies (`outside-h260/rootcheck/rootcheck.ts`, rules U01 and Q03).

- 217 of the 445 kills had a delete in flight. 22 sessions were left half-deleted: 13 by a kill at a random moment (of 307 such kills), 7 by a kill aimed at a delete (of 87), 2 by a kill in the first second behind a start (of 51).
- U01 ("a session whose use records are all deleted has no session record in the Memory Store from before the delete") was broken in 38 of 445 roots before the next start and in 38 of 445 behind it: no start repaired one. Each half-deleted session stayed so through 1 to 4 further starts, until the driver sent its delete again.
- Q03 ("no waiting capture job belongs to a session that was deleted"): 131 waiting jobs in those 38 roots, before and behind the start alike.
- One of them read by hand (`L4/k022-after`): use record `deleted_at` 1798547798853; Memory Store: `cache_state` 1 row (last activity 1798547693790), `transform_session_roots` 1, `pass_trace` 1, one waiting user job of 78 bytes of typed text.

**Run 2, what the product says of it** (`drivers/roads2/half-delete-surface.ts` on a copy of `L5/k023-after`, session `ses_d3e349402ffewy52h71KAplKV1`):

```
behind the start: memory.capture.status: {"completed":0,"failed":0,"pending":68,"prepared":0,"state":"available"}
eidnara-host status: {"schema":"eidnara.daemon/v1","command":"status","ok":true,"state":"running","reason":"healthy",...
session.delete sent once more: {"deleted_rows":7,"ok":true}
behind the second delete: memory.capture.status: {"completed":0,"failed":0,"pending":64,"prepared":0,"state":"available"}
```

The count `pending` held the 4 messages of a session that the kernel had marked deleted. The second delete removed 7 rows, and the checker then read U01 0 and Q03 0.

**Run 3, the words come back** (`drivers/roads2/half-delete-capture.ts`, then helper W's copy of seat h203's week rig with a model that offers one memory for each user message, `drivers/week/week-any.diff`). Root: the killed week root (Pi and OpenCode sessions, the repository's scripted Bedrock peer as the model).

1. `session.delete` of the Pi session `01a2c1c3-0818-7691-970e-4780b72b17dc` over the wire, SIGKILL of the daemon 4 ms behind the send (first try). The checker on the stopped root: `BAD U01 ... breaks 1`, `LEFT Q03 ... breaks 60` (30 user and 30 assistant messages, 425 to 517 bytes each).
2. A start with a model but no harness: 90 s, 0 capture calls, the 60 jobs still waiting (capture runs only once a harness is there).
3. One scripted day of ordinary sessions in the same projects (20 sessions, 10 turns each), daemon stopped. Read from the stores:

```
use records of the session: [{"deleted_at":1798550659640,"created_commit_seq":259,"invalidated_commit_seq":null}]
memories whose provenance names the session: 30; born behind the delete's mark: 30
  e.g. mem_a13d4d03f473682dbce9b4f975de679c born at commit 479 (120416 ms behind the delete's mark), live, source memory_capture, speaker user
jobs of the session: [{"role":"assistant","n":30,"stored":30,"waiting":0},{"role":"user","n":30,"stored":30,"waiting":0}]
session record still stands: {"n":1}
```

Thirty live memories, stored as the user's own statements, from a session whose delete the kernel had recorded two minutes earlier. The checker's rule Q05 names them (`BAD Q05 ... breaks 59`: 30 memories and 29 statement records); Q03 reads 0 by then, since the jobs are no longer waiting.

**Where it stands in the code.**
- The two steps and their order: `crates/daemon/src/lib.rs:8473` (`delete_kernel_step`) and `:8490-8491` (`store.delete_session`). The handler's own text names the recovery: "Recovery from a failed outcome is the caller's next `session.delete`" (`:8409`).
- The guard: `crates/daemon/src/lib.rs:8498` adds the id to the list behind step 2; `crates/daemon/src/memory_capture/deleted.rs:29-31`: "A daemon that starts again keeps none."
- The start: `resume_memory_capture_after_open` clears pauses only (`crates/memory-store/src/memory_capture.rs:760-768`); nothing reads the kernel's `deleted_at` against the queue.
- The plugin notes an OpenCode deletion under `context/deletions` ahead of its request and sends it again at the end of later turns (`packages/opencode-plugin/src/shared/session-deletions.ts:112-127`, `:136-174`). In run 3 the delete came over the wire, so no note stood. Pi notifies nothing.

**What I would change.** The kernel's mark is durable and already says what the memory list forgets. At the capture worker's start (or where it takes a job), leave out and delete a waiting job whose session's use records all read deleted; or let the start finish step 2 for each session whose use records all read deleted and whose `cache_state` row is older than the mark. Either closes the window with one read of a table the daemon already has. Until then the checker's U01 and Q03 are two cheap rules for `eidnara doctor` (finding `doctor-rules`).

**Limits.** The model of run 3 offers a memory for every user message; a real model stores what it judges to be a statement. Run 3 is one session on one root. Not established: whether the OpenCode plugin's own resend at the end of a later turn arrives before the capture worker takes the jobs (both start with the first turn behind the restart); what a session deleted this way shows in Pi, which sends no delete. The roots: `/data/tsw/tmp/h260.FVfAD5/k/out/` (kills), `.../x/hc-half-deleted`, `.../x/hc-after-week`; logs in `outside-h260/evidence/logs/half-delete-capture.log`, `week-any.tail.log`; the kill table in `outside-h260/evidence/tables.txt`.
