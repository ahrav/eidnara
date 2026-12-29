OUTSIDE explore: a second owner for what a delete owes the collector closes three cells of the table (tip against prototype)

## What I need

Nothing. This is an outside seat's finding for the lead: an idea with its prototype and a measured comparison.

## What I have

Seat h227 (explore, system), host x86_64, 96 cores. The idea comes from the built system itself: `session.delete` ends a capture in a durable commit and then hands its artifact to the collector once, from a set that lives in the memory of the process and of that one try (`ArtifactHandOver`, `hand_over`). Three of this seat's findings are the same gap seen from three sides: the one try is lost where the process ends between the commit and the hand-over, it is refused where the claim consumer has not yet passed the capture's descriptor, and it is refused where a search projection's hold stands; in each case nothing asks again, and the file waits 30 days. The Kernel already keeps what is needed to ask again: the ended row keeps its digest, and the commit that ended it carries the session-retirement key.

**The prototype** is commit `9a27d8cc1` on `eid-outside/eid-1/outside-h227-system`: 88 lines in three files.

- `KernelStore::artifacts_ended_by` (`crates/kernel/src/cas/gc.rs`, 48 lines): the digests of a retention class whose every evidence row has ended and of which a commit under a given operation-key prefix ended one since a given time, newest first, bounded.
- `source_capture::hand_over_owed` (`crates/daemon/src/source_capture.rs`, 34 lines): asks the collector (`reclaim_artifact`) for each such digest of `harness_capture` that a `source-session-retire:` commit ended within the capture retention and whose object still stands. The collector's own checks decide as today: a live row, a pin, a consumer that has not passed.
- `kernel_slice` (`crates/daemon/src/memory_reviewer/lifecycle.rs`, 11 lines): the maintenance pass, which runs at the start and every 30 s, calls it behind its own collection.

No schema changes, no new table, no new setting; the delete's own hand-over stays as it is.

**Tip against prototype**, the same scripts, release builds, each run on a fresh data root (the tip is `0ecf6da83`; "object" is the file of a deleted session's uncited message under `eidnara/context/kernel/artifacts/objects`):

| Cell | Protocol | Tip | Prototype |
| --- | --- | --- | --- |
| A delete inside the claim consumer's lag (the product's daemon, `lab3/real2.ts` and `real2p.ts`) | 8 sessions of 2 messages, deleted 10 ms, 1, 2, 3, 4, 6, 8 and 12 s behind the last turn; the stopped root read | 4 of 16 objects stand (those of the deletes at 10 ms and 1.0 s) | 0 of 16 stand (the stop came 45 s behind the last delete) |
| A delete killed (the product's daemon, `lab3/real4.ts` and `real4p.ts`) | 21 sessions, SIGKILL 0 to 36 ms behind the delete's send, start, the delete sent again; at the end each first message typed again | the untouched message's object stands behind 8 of 21 kills; of the three clean deletes 4 s behind typing, one left both objects | 0 of 21, and 0 of the three clean ones (45 s behind the last start); at the kills themselves the object stood in 10 of 21, so the pass took them |
| A hold of a current projection (the release fixture with the production search route, `lab/steps/pin.ts` on r5 and on r10) | one session; delete; 40 s; `search.lifecycle.rebuild` to `current`; 45 s | object stands in all four copies | object stands behind the delete, 40 s later and right behind the rebuild; 45 s behind the rebuild it is gone and the word stands in no file of the root |

**What it must not do, and what the runs say.**

- Take bytes that a live capture holds: the 21 messages typed again in the kill run kept their objects and read `bytes:71` (21 of 21); the kept sessions of the lag run read their bytes.
- Take an object under a hold: 40 s behind the delete, beside a current projection, the object stood (the pass ran in between).
- Change what a delete answers or how long it takes: the delete's code is untouched; three clean deletes took 24, 23 and 13 ms on the prototype against 23, 23 and 15 ms on the tip (three each, one host, no spread measured beyond these).
- Refuse a later publication of the same bytes: `artifact_ingestion_reservations` held no row at the end of the kill run, and each retyped message was captured.

**What it leaves open.** The capture that a memory cited and that an erase un-cites behind the session's delete (finding `delete-then-erase`) is a live row and is not touched. The family's `payloads` row and the seed (finding `family-keeps-payload`) are search files. A root with no consumer registered keeps every object (finding `object-stays`, shape D), since the collector's rule stands. The test `a_retried_delete_takes_the_objects_that_a_stopped_delete_left` stays red on purpose: the objects go at the next pass, within 30 s, not at the retry; a landing form could ask at the retry too.

**What was not measured.** The pass's cost on a large store: the read joins every ended row of the class to its commit, so its cost grows with the history, where the tree would want a cursor over commits or an index on `invalidated_commit_seq`; my stores held at most 108 evidence rows. A run of days. `cargo clippy` was not run; `cargo fmt` was. One unit test stands with it and passes: `the_maintenance_pass_takes_the_objects_that_a_stopped_delete_left` (`cargo test -p daemon --all-features --locked --lib stopped_delete_left`: 1 passed, 1 failed, the failed one being the retry's test above).

**The runs behind the table**, word for word, stand in `outside-h227/evidence/` on the branch and under `~/research/outside/`: `lab3/real2.log` and `real2p.log`, `real4.log` and `real4p.log`, and the reports of the roots r4, r8, r7, r9, r5 and r10. Two lines of them: tip, `rk02 plain2 refused:ReferenceUnavailable(ended@85) desc:ended@85 cited:[] object:stands files:[object:f19a7f06]`; prototype, the same trial, `plain2 refused ... object:absent files:[]`; and for the hold, `r5-pn1-rebuilt-45s: refused:ReferenceUnavailable(ended@134) ... object:stands files:[object:95ade481]` against `r10-pn1-rebuilt-45s: refused:ReferenceUnavailable(ended@12) ... object:absent files:[]`.
