OUTSIDE explore: a session id that one person deleted takes no memory from another person's session of that id, and the answer says accepted

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h413 (explore, system; statement O2.3), host x86_64, default branch at `408858314f`, branch `eid-outside/eid-1/outside-h413-system` at `86a03f0101` (tests that print; the product lines of this path are the default branch's). Run: `cargo test -p daemon --all-features --locked --lib --no-run`, then `target/debug/deps/daemon-27aad867b4a70b2b bounds_census_a_session_id_deleted --nocapture --test-threads 1` (3 tests, 0.55 s); the lines stand in `~/research/outside/h413/run-deleted-record-tip.txt`.

**What I saw.** The capture gate keeps a record of the sessions deleted since the daemon started (`DeletedSessions`, `crates/daemon/src/memory_capture/deleted.rs:43`). It is counted under the bare session id, it names at most four projects an id (`MAX_DELETED_PROJECTS`, line 13: "A session whose deletions were for more of them counts as deleted for every one"), and a project there has no person: `contains_in` (line 79) compares `queue_project(key)`, the part of the queue's key ahead of the principal. A `memory.capture` of a session that the record names is answered `{"state":"accepted","jobs":[]}` (`crates/daemon/src/memory_capture.rs:2894` and `2895`), and nothing is stored. The lineage rule gives the id to its next holder once the first one's rows are deleted; the record does not.

**The runs, word for word.** Each holder makes the session `ses` by one accepted pass, hands in one typed rule and sends `session.delete`; its route is then closed.

| case | the next holder's first pass | its typed rule | its status | rows of `memory_capture_jobs` |
| --- | --- | --- | --- | --- |
| alice deletes `ses` at a project; bob makes `ses` anew at the same project | `"committed":true` | `{"jobs":[],"state":"accepted"}` | `{"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}` | 0 |
| `ses` deleted in five projects, made anew in a sixth (no names) | `"committed":true` | `{"jobs":[],"state":"accepted"}` | pending 0 | 0 |
| control: `ses` deleted in four projects, made anew in a fifth | `"committed":true` | `{"jobs":["ce06e73dc894…"],"state":"accepted"}` | pending 1 | 1 (`u9`) |

In each case the deleting holder's own rule was accepted with a job ahead of its delete (`{"jobs":["7d2270a9…"],"state":"accepted"}`), and the delete answered `{"deleted_rows":7,"ok":true}` (6 rows without a name).

**Counts.** 1 delete by one person ends capture for the id at that project for every other person; 5 deletes in 5 projects end it for every project of the data root. It stays so until the daemon starts again or 4,096 other sessions were deleted (`MAX_DELETED_SESSIONS`, line 11). The second holder is told `accepted` each time, and `pending: 0`: 0 words say that its rule was passed over.

**Against the statement.** O2.3: another user with the same directory and session name receives nothing, and identical session identifiers do not interfere. The second person receives nothing of the first, which holds. The first person's delete takes the second person's typed rules away, at the same directory under the same session name, with no word: that is interference by the name alone. A person with another session id at the same project is not touched.

**The documents.** `docs/host-wire-protocol.md:1332` says it for projects: an `accepted` with no `jobs` "answers a request of a deleted session from a project that one of its deletions was for, or from any project where its deletions were for more than four projects". `README.md:1623` to `1624` says it for the same person's Pi that still has the session open ("Eidnara takes no memory from what you type there until its daemon starts again, or 4,096 other sessions were deleted"). No sentence says that it holds for another `principal` who opens a session of that id later, and "Two people on one machine" (`README.md:484`, the sentence at line `500`) says of two people with a `principal` each that "what was captured under a name is given to sessions of that name alone"; here nothing is captured under the second name at all.

**What I would change.** The record names the reader where the deleting route named a person: the queue's whole key in place of `queue_project(key)` in `insert` and `contains_in`, so that a late request of the deleted conversation is still passed over and another person's new conversation is not. For the five projects: the fifth project's name takes the place of the oldest in the entry, or the answer to a session that the lineage rule has made anew is not `accepted`. Not built; the page collector was the bet's prototype.

**Limits.** In process, on the handler of the tip; no plugin. The two holders use the id one after the other, as the lineage rule requires: while the first one's session stands, the second is refused it (`session_unresolved`). I did not run the eviction at 4,096.
