OUTSIDE explore: an erase that ends the capture its record cited, where no live row is left to cite it (tip against prototype)

## What I need

Nothing. This is an outside seat's finding for the lead: the prototype and the measured comparison behind `OUTSIDE-explore-delete-then-erase`.

## What I have

Seat h227 (explore, system), host x86_64. The finding: a session is deleted, then the memory captured from it is erased to `done`; the erased rule's own message still reads by its evidence id for the rest of its 30 days, and no act of the person's ends it.

**The prototype** is commit `fbcb42020` on `eid-outside/eid-1/outside-h227-system`, 43 lines in two files, no new mechanism:

- `Envelope::evidence_cited_by_decision` (`crates/kernel/src/slice/write.rs`, 27 lines): the evidence of one retention class that a decision cites by its own row and by its events.
- `retire_claims` (`crates/daemon/src/kernel_routes/erase.rs`, 16 lines): beside the claim sources of the erased revisions it passes the harness captures that those revisions cited to the existing `retire_uncited_evidence`. That function retires an id only where `evidence_standing` says `retirable`, that is live and cited by no live row; a live descriptor is such a row. So a capture whose session stands is left exactly as today, and a capture whose session was deleted or whose descriptor expired ends with its last citing record. Its digest joins the erase's own hand-overs.

**Tip against prototype.**

| Check | Tip `0ecf6da83` | Prototype |
| --- | --- | --- |
| `evidence::an_erase_behind_a_session_delete_ends_the_capture_that_the_memory_cited` (the order delete, erase) | fails: `left: Ok([107, 101, 112, 116, ...])  right: Err(ReferenceUnavailable)` | passes |
| Its control `evidence::a_session_delete_behind_an_erase_ends_the_capture_that_the_memory_cited` (the order erase, delete; ahead of the delete the capture of the live session must still read) | passes | passes |
| The whole target, `cargo test -p daemon --all-features --locked --test workspace_lifecycle` | not run whole at the tip by this seat; its three added tests alone: 1 passes, 2 fail | 81 passed, 1 failed; the failed one is the seat's test of the family's `payloads`, which this prototype does not touch |
| The lab, the release fixture with the production search route, projection `current`: a session with a cited rule and a plain message; the wire's `session.delete` (`{"deleted_rows":15,"ok":true}`); `eidnara-host workspace erase-record` (`pending`, `search_projection`), `search rebuild`, the erase again (`{"joined":[],"state":"done"}`, exit 0); a copy of the running root right behind it | data root r2: the rule's message `bytes:74 desc:ended@180 cited:[] object:stands`, the word `h227m2rule` in `object:3c9371b4` | data root r10: `refused:ReferenceUnavailable(ended@31) desc:ended@28 cited:[] object:absent`, the word in no file of the root |

**What it must not do.** End the capture of a session that still stands: the control test reads the capture between the erase and the delete and gets its bytes. End evidence of another class: the Kernel's read names `harness_capture` alone. Change an erase's answer: the erase on r10 answered as on r2, `pending` with `search_projection`, then `done`.

**What was not measured.** An erase of a record with many revisions or of a whole project (`erase_project` runs the same `retire_claims` in chunks; the added read is one statement a decision). A capture that two memories cite, of which one is erased (by the rule above it stays, since a live row cites it; not run). `cargo clippy` was not run.

The runs stand in `outside-h227/evidence/` on the branch: the reports `r2-m2-deleted`, `r2-m2-erased`, `r10-m2-deleted`, `r10-m2-erased`, `r10-m2-erased-45s`, and `test-proto4.log`, `test-wl-all.log`.
