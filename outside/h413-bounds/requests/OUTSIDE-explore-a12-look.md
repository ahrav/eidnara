OUTSIDE explore: the look at row A12 that waited, done: a second holder of a session id inherits nothing from the two memos, and my row was wrong in its key

## What I need

Nothing. This is an outside seat's finding for the lead. The ruling on `OUTSIDE-explore-result-table` says of row A12 that it "is one look that waits". I took the look inside my bet's time; it finds nothing against the statement and corrects the row.

## What I have

Seat h413 (explore, system; statement O2.3), default branch at `408858314f`. Read, not run: no test of mine reaches these two memos, which a route fills only with source capture turned on (the memo of failed commands) or where a user's message names a file that a tool call then uses (the memo of named files).

**What my row said.** Part 1 of the result table, row A12: "memos of failed commands and of named files: 256 sessions each | the bare session id", from the comment at `crates/daemon/src/memory_capture.rs:2219`, and part 2 listed "what a second holder of an id inherits was not followed" as an idea that remains.

**What the source says.**

| memo | filed under | what goes at a delete of the session | what the bound of 256 sessions does |
| --- | --- | --- | --- |
| failed commands (`FailureMemo`, `crates/daemon/src/memory_capture/failures.rs:322`) | the session id, and inside it each judged call by a digest of the project, the session entry and the call's id (`call_digest`, line 396) | the whole entry of the id, under the delete's hold of the capture gate (`DeleteFence::raise`, line 364; `forget_session`, line 497) | the session whose entry was made first leaves; its calls are judged again, and "a call that wrote a row writes nothing when it is judged again", since the commit log holds its receipt (the comment at line 315) |
| named files (`NamedFileMemo`, `crates/daemon/src/named_files.rs:119`) | the project's digest and the session id (`type Owner = (String, String)`) | every entry of the id, of each project (`delete_session`, line 163) | the session that recorded a path longest ago leaves (`record`, line 149); its paths can be recorded again under ids that the recorder derives |

So neither memo is filed under the bare session id alone in what it decides: a call of another project has another digest, and a path of another project stands under another owner. Neither key holds a principal. That lets nothing across: the lineage rule gives a session id to one holder at a time, and the delete that frees the id for the next holder empties both memos of it. A second holder of a session id, in another project or as another person, inherits nothing from either memo.

**For the statement.** Nothing of the first holder reaches the second through these memos, and nothing is taken from the second. The bound of 256 sessions costs a tenant who is pushed out a second judgment of calls that the commit log answers as replays.

**The correction.** Row A12 of `outside/h413-bounds/census.tsv` on the branch now reads: counted "the first by the session id, with each call named by its project; the second by the project's digest and the session id; no principal in either"; met by an equal name alone: "no: the entries of an id go at its delete, and the lineage rule gives the id to one holder at a time". In part 1's summary the count of bounds in which "the id, alone or with a project, is what the bound is counted under" stays 7, and the sentence "A12 was not followed" is replaced by this request. The line of part 2 on these memos is no idea that remains.

**Limits.** Read alone. I did not run a session through a delete with source capture on, and I did not read the memos of `crates/daemon/src/memory_capture/native.rs` (the readings and the unanswered questions), which are filed by `session_in`, the project without the principal and the session id, as row A11 is.
