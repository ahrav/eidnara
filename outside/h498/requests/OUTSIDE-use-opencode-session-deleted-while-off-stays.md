OUTSIDE use: an OpenCode session deleted while Eidnara was off keeps its rows in Eidnara's store, its waiting text becomes a memory at the return, and no command of the documents reaches either

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h498 (use, usability; for the source's statement O4.5). Build: `origin/main` at `f8c23f1c8b2cf32543630809d4ba10b9f052c248`, installed by the README's Install block on x86_64 (the eight locked inputs from the host tarball of the release `eidnara-2026.12.29`, 8 of 8 by the lock's sums, no `inputs:fetch`). OpenCode 1.19.6, a scripted model on this host (the rig of seat h303). One person, `o1`, a HOME of its own, the documents' default places. Records: `~/research/outside/h498/rec/o1.transcript` (every step by its label), `rec/peer-o1/x4.jsonl` (what the model was sent), and the same on the branch `eid-outside/eid-1/outside-h498-usability` under `outside/h498/`.

**The case in which the statement is not met, and where the documented path stops.** O4.5: "deleted content stays absent once the integration is enabled again". In OpenCode a session that a person deletes while Eidnara is off (`"enabled": false`, the README's "Turning Eidnara off") is deleted in OpenCode alone. Once Eidnara is on again, (1) what Eidnara stored of that session still stands in its Memory Store, (2) a sentence that still waited in it is sent to the model and becomes a memory in the block, and (3) the documents name no command that reaches the rows: OpenCode no longer has the session, and `/eidnara-forget` is Pi's.

What I did, by the transcript's labels:

1. On. `x1`: "The search cluster is qvx91zed.", "The payment sandbox is qvx92zed." (two memories). `x2`, while the provider refused the capture call: "The vault path is qvx93zed." (it waits). `x3`, the same way: "The alert channel is qvx94zed." (kept). `/eidnara-status` in `x3`: `8 messages wait to be read for memory`.
2. Off (`turn-off-o1`), step 2 of "Turning Eidnara off". `eidnara doctor --harness opencode` said: `PASS Eidnara is disabled (enabled: false); doctor leaves OpenCode's compaction settings, DCP, and OMO hooks as found` and `What you type while it is disabled is not read into memory when you turn it on again by changing your user file; … What was stored before stays and is served again then.`
3. While off, at a shell in the project (`oc-delete-x2-while-off`, `oc-delete-x1-while-off`):

```
$ opencode session delete ses_d30a755c5ffecf6FO6eIA4pQWN
Session ses_d30a755c5ffecf6FO6eIA4pQWN deleted
$ opencode session delete ses_d30a7a6ffffepVclGpjZakmjqJ
Session ses_d30a7a6ffffepVclGpjZakmjqJ deleted
```

   No note of these deletions took effect: the sessions' rows stood behind every later start (step 5). (At its first writing this line named `~/.local/share/eidnara/deletions`, which is not where notes stand; they stand under `eidnara/context/deletions`, which I did not list in that minute. Listed at 04:47 UTC it is empty, while the rows of these sessions stand.)
4. On again (`turn-on-o1`, the line taken out by an edit). The first OpenCode behind the return, a new session `x4`. Before the typed "Hello." went out (03:44:32.785), the model's peer logged:

```
03:44:31.835 memory_capture  "messages":[{"id":"source_1","role":"user","text":"The vault path is qvx93zed."}]   reply names it as one rule
03:44:32.785 conversation    <project-memory> holds qvx91zed, qvx92zed, qvx93zed, qvx94zed
```

   `/eidnara-memory-mark list`: `4 memories … - mem_3c60ad1917602fe4d4a3c491763c2892  block: User stated: The vault path is qvx93zed.` OpenCode showed no toast at that start (`"toldAtOpen":[]`, `"toldInAll":[]`).
5. What Eidnara's Memory Store holds of the two deleted sessions, read on a copy of `eidnara/context/store.db` (`tables-o1-memory-…`, `rig/tables.ts`), behind the return, behind one more `eidnara daemon stop` and start, and 35 s further on:

```
qvx91zed  cache_state.core_state: … ses_d30a755c5ffecf6FO6eIA4pQWN=1      (the block that the deleted session x2 was shown)
qvx91zed  tags.source_bytes: 1 rows by session_id: ses_d30a7a6ffffepVclGpjZakmjqJ=1   (the deleted session x1's own message)
qvx93zed  tags.source_bytes: 1 rows by session_id: ses_d30a755c5ffecf6FO6eIA4pQWN=1   (the deleted session x2's own message)
```

6. The control, with the plugin on (`x5`, `oc-delete-x5-while-on`): a session with "The control cluster is qvx95zed.", then `opencode session delete ses_d30a5e1d2ffeJoNSPbGZYCzdXq`. `store.db` held the word in 1 place before and in 0 behind (`scan-95-before-delete`, `scan-95-after-delete`; `total rows that hold qvx95zed: 0`). So the rows of step 5 are what a delete with the plugin on takes away.
7. The ways a person has left, each tried:
   - `opencode session delete ses_d30a755c5ffecf6FO6eIA4pQWN` once more, now with the plugin on: `Error: Session not found: ses_d30a755c5ffecf6FO6eIA4pQWN`, status 1.
   - `/eidnara-forget`: the README says that it leaves out "one whose id begins with `ses` or `gw-`, as those of OpenCode and of the gateway do", and OpenCode has no such command (`packages/opencode-plugin/src` names it in `shared/drop-waiting.ts` alone).
   - `/eidnara-memory-mark list ses_d30a755c5ffecf6FO6eIA4pQWN`, to find the memory made of the deleted session: `No memory of …/work/shop has "ses_d30a755c5ffecf6fo6eia4pqwn".`
   - `eidnara --help` and `eidnara-host workspace --help`: no command takes a session. "Deleting one project's memory" says of itself that "a delete leaves its sessions' history". What is left is "Removing what Eidnara stored": the whole data root, every project.

**Sentences of the README that the run contradicts.**

- "Erasing one memory": "A session that typed the text or was shown it keeps it in its stored history; on OpenCode deleting that session removes that history". Here deleting the session removed nothing of it (step 5), and the person who follows "Erasing one memory" for a value that must not be sent again cannot end that road.
- README lines 901 to 903, on `/eidnara-memory-mark drop-waiting`: "the words stay in that session's stored history, until the session is deleted in OpenCode". The session is deleted in OpenCode, and the words stay.
- The sentence that is right, and gives no way on: "Deleting an OpenCode session where Eidnara's plugin is on removes its session rows from Eidnara's Memory Store". For a session deleted where it is not on, the README has one line, in the pinned build's way back: "the rows of a deleted session return and stay, since OpenCode no longer has that session to delete".

**Where it stands.** `packages/opencode-plugin/src/shared/session-deletions.ts`: a deletion is noted when OpenCode reports it, and the note is sent until the daemon confirms. A plugin that is off is told nothing, writes no note, and nothing at a later start compares the sessions that the store holds for the project with those that OpenCode still has. Pi has that comparison by its files (`packages/pi-plugin/src/opened-sessions.ts`, `goneSessions`) and a command over it; in my Pi run the two sessions deleted while off were both listed and deleted by `/eidnara-forget` (request `OUTSIDE-use-deleted-while-off-read-at-return`).

**What I would change.**

1. The product: give OpenCode the same road as Pi. At a start of the plugin, or as a command, take the sessions of this project that the daemon's store holds and ask OpenCode for each (`session.get`); for one that OpenCode answers "not found", ask the person as `/eidnara-forget` does, and write the note that `session-deletions.ts` already sends. The waiting messages of such a session are held back until the answer, as in my first finding.
2. The README, until then: at "Turning Eidnara off" and at the two sentences above, the words "where Eidnara's plugin is on", and that a session deleted in OpenCode while Eidnara is off keeps its stored history, with "Removing what Eidnara stored" as the only way to take it out; and the advice to delete such a session before step 2, or after Eidnara is on again.

Counts: OpenCode sessions deleted while off: 2. Rows of them in `store.db` behind the return: 3 that hold a marked word (of a control deleted with the plugin on: 0). Waiting sentences of them sent to the model and stored as a memory at the return: 1 of 1. Commands of the documents that take the rows away short of the whole data root: 0.
