OUTSIDE explore: the scripted provider's delete of a workspace leaves its pointers, and no case holds what a delete does to one

## What I need

Nothing. This is an outside seat's finding for the lead. It lies beside my bet (I met it while looking for a way to run the spec's KTD13) and I went no further into it.

## What I have

Seat h409 (explore, fields; O3.2). Build: the default branch's tip `3e3647d13c`, host x86_64; the test file `crates/portable-conformance/tests/outside_h409.rs` on `eid-outside/eid-1/outside-h409-fields`.

**What I saw.** The spec #2433, KTD13: "A workspace's delete takes the rows as it takes every decision; their ids and orders stand, so a host hands in again above its last order." On the scripted provider, which is the one build that serves `host_references` on the default branch, the statement that deletes a workspace's memory leaves each pointer that was handed in for that workspace: a Find goes on naming it, and a later hand-in is judged against it as against one that stands.

`cargo test --release --locked -p portable-conformance --test outside_h409 -- --ignored --nocapture h409_delete` (a workspace that is no existing project is stated, a gateway bound for it, revision 1 handed in at order 5, the workspace deleted by `Statement::Delete`, then a Find and two hand-ins), word for word (`~/research/outside/delete.log`):

```
H409 delete: the workspace stated Ok(None); refer(revision 1, order 5, fields 1) -> written; the delete Ok(None); Find Some(1); refer(revision 2, order 1, fields 2) -> changed(revision 1); refer(revision 2, order 6, fields 2) -> written
```

**Where it stands.** `crates/portable-conformance/src/scripted.rs`, `Statement::Delete` in `seed`: it marks the rows of `memory` of the workspace's owner as not live and does not touch `store.references`. `crates/portable-conformance/src/provider.rs` states the statement as "An operator's delete of the memory of a workspace that is no existing project: an erase of each of its memories". No case file holds a `delete` beside a `refer` (10 files under `fixtures-version-2/` hold a `refer`, the ten `reference-*.json`, and none of them a `delete`; `grep -l` over both directories), and `docs/portable-contract.md` has no sentence yet on a delete and a reference, which the spec leaves to T3b.

**Why it matters for O3.2.** Once the real build takes a workspace's pointers at its delete (T3a, in work as #2435), the two providers part on a statement that the suite already has, and no case can tell a real build that keeps a deleted workspace's identifiers and fields from one that takes them: the first half of the statement ("identifiers and permitted metadata alone") would be unheld by the shared cases at the one act that is meant to end everything a workspace left.

**What I would change.** In T3b, beside the sentence on a delete: the scripted provider's `Delete` takes the workspace's references and keeps each order (two lines in `seed`), and one case file states a pointer, the delete, a Find that names nothing and a hand-in that is `missing` at the old order and `written` above it. The planted fault it rejects is the provider as it stands today.

**Limits.** One run of one workspace on the scripted provider. I did not run the ticket's branch, where the daemon's test of the delete stands (`crates/daemon/tests/workspace_lifecycle/references.rs` on `eid/eid-1/2435-anew-reference-rows`, read by its name alone).
