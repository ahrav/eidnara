OUTSIDE explore: on the head of the archive draft (#2269, base before #2234) A's session delete still removes six of B's stored rows; the same walk on the default branch's tip removes none

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h287 (explore, system), host x86_64. `draft` = head of `eid/eid-1/2269-archive-restore` at e0b02f8f9, whose merge base with the default branch is 86f0f2dba, 203 commits behind the tip 205b64e83 and before #2234 (7d01f2648, "A session id alone opens no session of another project"). Both builds release, the same walk on each (`walk.sh r1 o1 ...`), B never called.

What the frame table shows on the draft and not on the tip, by rows of B (rows that hold a name of B alone):

```
step o1-02-write (A's sessions; A's standup, late and gone have the ids of B's sessions)
  store.cache_state              -2 of B   (the stored blocks of B's sessions late and standup, with B's memories in them)
  store.transform_session_roots  -2 +2 of B (B's late and standup, observed_at moved to the time of A's sessions)
  B's answers: session.status of B's standup says receive_count 10 where it said 5, of B's late 2 where it said 1
step o1-10-sessiondelete (A deletes its session standup)
  $ wire.ts <connection> <A's folder> pi standup '{"method":"session.delete"}'
  {"deleted_rows":32,"ok":true}
  store.memory_capture_jobs      -6 of B   (project 85f4c2ee66a2..., session standup: the three user and three assistant messages of B's standup)
  store.transform_session_roots  -1 of B   (B's standup)
  store.block_identities         -8 under the shared name standup
tip, the same two steps: 0 rows of B; A's session.delete answers
  {"error":"HostCallError: this session is not open on this route; start a new session.","code":"session_unresolved","kind":"terminal"}
```

The archive, the restore and `workspace show` of the draft themselves changed no row and no file of B in three orders (the table request has the lines). So the draft's own work holds the frame; what it carries is the old session rule of its base. It matters at one place: the draft's isolation test (`crates/daemon/tests/workspace_lifecycle/isolation.rs`, from #2251) compares answers, and a head that is merged and tested before the default branch's #2234 is in it would pass with B's rows deleted by a neighbour's `session.delete`. What I would do: run the lifecycle tests of #2269 and #2270 again behind their merge of the default branch, and hold one case there in which two workspaces have a session of one id and one of them deletes it, by B's stored rows and not by its answers alone. The files: `results/table-draft-o1.md` and the detail under `~/research/outside/` (`dr-o1-10-sessiondelete-vs.tsv`).
