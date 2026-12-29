OUTSIDE explore: the evidence of a document that the tip already retired stays live under the prototype (1 of 1 row, behind two compositions): the measurement for the point the lead's ruling names

## What I need

Nothing. This is an outside seat's finding for the lead. The ruling on `OUTSIDE-explore-rebuild-brings-back-a-gone-document.md` says that K1 has to answer "what your note does not name, the evidence of documents that an earlier build already retired"; this is the run for it.

## What I have

Seat h264 (explore, system), x86_64, OpenCode 1.19.6, `direct_host_fixture` of the tip (`c7abf6afca63`) and of my branch's head (the prototype's second commit, `995d564d1`), one data root for both (`outside/h264/rig/walk-upgrade.test.ts` on my branch, one run, 13 s).

**The walk.** Source capture on, four listed documents. On the tip's daemon a session captures them; `STRUCTURE.md` is deleted and a second session composes, so the tip retires the descriptor by its own rule. The daemon is stopped (SIGTERM) and the branch's daemon starts on the same data root; a third session composes. Then `docs/GUIDE.md` leaves the list, the daemon and OpenCode start anew, and a fourth session composes. After each phase: the kernel's live document descriptors (the fixture's control) and the `canonical` rows of `evidence_meta`, by byte count (2,385 `ARCHITECTURE.md`, 2,421 `STRUCTURE.md`, 2,456 `docs/GUIDE.md`, 2,492 `docs/LOCKED.md`).

| phase | live document descriptors | evidence rows |
|---|---|---|
| the tip: captured, `STRUCTURE.md` deleted, a composition | A, G, L | 2385 live, 2421 live, 2456 live, 2492 live |
| the branch's daemon on the same store, a composition | A, G, L | 2385 live, 2421 live, 2456 live, 2492 live |
| the branch's daemon, `docs/GUIDE.md` off the list, a composition | A, L | 2385 live, 2421 live, 2456 invalidated, 2492 live |

So the prototype ends the evidence of a document at the moment it retires the document's row (the de-listed one, 2456), and it does not reach evidence whose row an earlier build retired alone: the deleted document's 2,421 bytes stay as a live `canonical` row with no deadline and no live row that cites it, behind two compositions of the branch's daemon.

**Where it stands.** `retire_document` (`crates/daemon/src/source_capture.rs`) asks `source_descriptor_evidence` for the row it is about to retire; nothing lists evidence that no live row cites for the class of documents. For a session's captures the kernel has that listing (`captures_without_live_descriptor`, used by `retire_session_pages`), bound to `harness_capture` evidence; a document's evidence is `canonical`.

**What I would change in K1.** One listing of live capture-domain `canonical` evidence of a project that no live row cites, taken once behind a start (or by the pass that composes), and retired through `retire_uncited_evidence`, which already leaves what a memory or another live row cites. I did not build it: which rows are the capture's own among `canonical` evidence needs the kernel's rule for "retained alone" (the receipt key prefix `source-evidence:` that `evidence_holder.rs` reads), and I did not read that far.

**Limits.** One run, one document, one store; the earlier build is the tip's library in the fixture, not a released build.
