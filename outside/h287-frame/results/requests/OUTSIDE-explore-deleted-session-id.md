OUTSIDE explore: a session id that B deleted is taken by A's next session, and B is refused under it and loses capture

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h287 (explore, system), host x86_64. Builds: `tip` = default branch at 205b64e83, release; `draft` = head of `eid/eid-1/2269-archive-restore` at e0b02f8f9 (its base is 86f0f2dba, before #2234), release. One data root, two workspaces with the same folder name: A = `<scratch>/tp/w/acme/app`, B = `<scratch>/tp/w/zeta/app`.

What I saw. The frame walk held B's answers byte for byte (three idle askings: 10 of 10 files equal) until A's step "write". From that step on, 2 of B's 10 answer files differ on both builds, one line each, and both lines are about the session id `gone`: a Pi session of B that B itself had deleted with `session.delete` before the baseline. In A's step "write" A opens a Pi session of its own, in its own folder, that has the same id. Nothing of B was called.

The smallest run that shows it (tip; two copies of the snapshot `b1`, which holds B alone; `r5c` is the control, where A does nothing; file `outside/h287-frame/results/f1-deleted-session-id.txt` on the branch):

```
--- before, both roots: B reads the notes of its deleted session gone
$ bun wire.ts <root>/eidnara/run/connection.json <B's folder> pi gone '{"name":"eidnara_note","arguments":{"action":"read"}}'
{"content":[{"text":"## Notes\n\nNo session notes or conditional notes.","type":"text"}],"isError":false}     (both roots)
--- treatment root alone: A opens a session of its own, in its own folder, under the id gone
$ H287_CALL_PREFIX=a- day.sh r5t acme <A's folder> pi gone fixture/pi-gone.json
{"session":"gone","steps":2,"requests":5,"notices":1}       "Saved session note #6."
--- after: B reads the notes of gone again
control:   {"content":[{"text":"## Notes\n\nNo session notes or conditional notes.","type":"text"}],"isError":false}
treatment: {"error":"HostCallError: this session is not open on this route; start a new session.","code":"session_unresolved","kind":"terminal"}
--- B opens a new Pi session in its own folder under its own old id gone (a typed rule, a note written, the notes read)
control:   "Saved session note #6."   then the read: "## Session Notes\n\n- **#6**: A note in the session that B opens again. ..."
treatment: second notice "warning: This session's memory belongs to another folder, so its messages are not queued for new memory here. Eidnara can still keep other records of the session for this folder. To save memory here, fork this session."
           "Error: Rust module eidnara_note failed. this session is not open on this route; start a new session."   (the write and the read)
```

What it costs B, counted in the stores of the two roots behind that last session (the typed rule was "Reviews happen on Thursdays."):

```
control r5c:   notes of session gone: B's #6; memory_capture_jobs of session gone: 6 rows, all under B's project (8c4259944e1b...); decisions that hold "Reviews" and "Thursdays": 2
treatment r5t: notes of session gone: A's #6 alone; memory_capture_jobs of session gone: 4 rows, all under A's project (080172056893...), none of B's; decisions that hold "Reviews" and "Thursdays": 0
```

So one act inside workspace A (a session whose chosen id equals one that B had and deleted) decides whether a rule typed in B reaches B's memory, and B is told that its own folder's session "belongs to another folder". On the draft build the words to B are `this session's context lineage belongs to another project root; start a new session in this directory.`

The other direction shows in the same walk: A's sessions `standup` and `late`, whose ids B holds alive, got the same notice on both builds, and on the tip A's `eidnara_note` in them fails with `this session is not open on this route` (that is #2234's rule working as written; A's typed rule in `late` is not queued).

Where it stands. The session's lineage is one row a session id, whatever the folder: `transform_session_roots(session_id, project_root, observed_at)` in the Memory Store (`crates/memory-store/src/lib.rs`, the inserts near lines 12746 and 14774; rows end by `prune_transform_session_roots`, `row_ends.rs:203`). B's `session.delete` removes B's row, so the id is free for the first folder that opens it next. #2234 (#2160) made a second folder's use of a held id a refusal; it did not make the id two ids.

What I would change. Either of two, the first the smaller: (1) a deleted session keeps its id for its folder for as long as the store keeps a record of the delete, so A's later session under that id is refused as any held id is and B's answers do not move; (2) key the lineage by folder and id together, so that equal chosen ids in two workspaces are two sessions; the owner's isolation set names "identical session identifiers" for two organizations, and under today's rule the second of them gets no capture in such a session. What a pass leaves unestablished: I ran Pi sessions alone on this point (OpenCode draws its ids itself), once on each build in the walk and in the control pair on the tip, whose scripted sessions carry call ids of their own; a first run of the pair repeated the deleted session's call ids and met the command ledger's replay, which is finding `OUTSIDE-explore-ledger-answers-across-folders` and not this one.
