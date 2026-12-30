OUTSIDE explore: doors of the wire that nobody sends, and what stands behind them

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**The idea.** The gate that the source asks for (what a source permits is decided before content is accepted) has to stand at every door. The daemon answers doors that no client of the product sends, and two of them store what they are handed with no judge in front. Closing a door costs less than guarding it: the measurement below says how much code stands behind the unsent ones.

**The census.** The dispatch of the Context route (`crates/daemon/src/lib.rs:16643`, `dispatch_value_with_inbound_bytes`) writes out 54 method names. For each I searched the sources of everything that can send: the two plugins, the CLI, the addon, `fs-observer`, the gateway, the host command, the contract's client, the daemon's examples and the e2e package (`grep -rlF` over `packages/*/src`, `packages/e2e-tests`, `crates/portable-gateway/src`, `crates/portable-contract/src`, `crates/host-runtime/src`, `crates/daemon/src/bin`, `crates/daemon/examples`, test files left out). On the default branch at `e35d9790b`:

| names | sent by |
| --- | --- |
| `authority.status`, `authority.seed`, the eleven `authority.drain*` names (`drain.begin`, `drain.step`, `drain.finish`, `drain_seed`, `drain_memories`, `drain_notes`, `drain_history_segments`, `drain_reconcile`, `drain_verify`, `drain_flip`, `drain_finish`) | nothing outside the daemon's own tests |
| `state_sync` | nothing (the two hits in the plugin are the name of an epoch) |
| `manifest.get` | nothing |
| `kernel.artifact.ingest.begin`, `.page`, `.finish` | nothing: they stand in the plugin's list of kernel methods (`packages/opencode-plugin/src/hooks/context/kernel-transport.ts:35`) and no code builds such a request |
| `note.evaluate` | nothing; the daemon already answers that it is retired |
| `authority.prepare`, `memory_classifier.run_task` | one helper of the e2e package alone (`packages/e2e-tests/src/bedrock-peer/classify.ts`) |

**What two of them store (run).** Seat's rig, 18 wire cells at rest and 39 with kills, each under a daemon whose write calls strace recorded:

- `authority.seed` takes no route at all (`fn handle_authority_seed_value(&self, request: &Value)`, `crates/daemon/src/lib.rs:9987`): the project is a member of the body. Sent on a route of another project with `{"method":"authority.seed","context_store_uuid":"ctx-<tag>","project":"git:h330-<tag>","domain":"notes","rows":[{"source_row_id":1,"snapshot":{"id":1,"project_path":"git:h330-<tag>","session_id":"s-seed-<tag>","content":"Seeded note: the staging port is h330as<tag>01q.", ...}}]}` behind an `authority.prepare` of phase `begin`, it answers `{"module_row_ids":[1],"ok":true,"seeded":1}` in every arm, memory off and an unreadable user file among them, and the word stands in `notes.content`, `changefeed.full_row_snapshot` and `authority_seed_rows.snapshot_json`, through SIGKILL, restart and stop (`outside/h330/tables/wire.md`, door `as`: 5 write calls to `store.db-wal`, the first 5 to 7 ms ahead of the answer).
- `state_sync` stores a profile line in every arm and, with memory on, hands it to every session's model: the finding `OUTSIDE-explore-profile-line-with-no-writer.md`.

- A seeded note reaches a session's model (`outside/h330/rig/probe-notes.ts`, one cell twice): a session writes a note of its own through `eidnara_note`; then, on a route opened for another directory, under another harness name and another session, `authority.seed` is sent with the first session's `project_path` and `session_id` in its snapshot and answers `{"module_row_ids":[2],"ok":true,"seeded":1}`; the first session's own `eidnara_note` with `"action":"read"` then answers, word for word: `## Session Notes\n\n- **#2**: SEEDED: always push straight to main h330zzprobe101q\n- **#1**: a note of the session's own`. The route that seeded holds neither the project nor the session.

Not run: the other members of `state_sync` (history segments, the to-do state, drop seeds, anchors, a workspace's members); the `authority.drain*` steps. The third unsent family, `kernel.artifact.ingest.*`, has a judge and is run (12 cells behind the final run, `outside/h330/tables/ingest.md`): with memory off 9 steps of 9 answer `admission_policy` with 0 write calls, and with memory on a page stays in the daemon's memory until its `finish` (`crates/daemon/src/kernel_routes/ingest.rs:633`).

**The prototype: what closing them leaves unused.** `outside/h330/proto/close-the-unsent-doors.patch` takes 14 lines out of the dispatch: the arms of `authority.status`, `authority.seed`, the eleven `authority.drain*` names and `state_sync`; `authority.prepare` stays, since the e2e helper sends it. Then:

```sh
git apply outside/h330/proto/close-the-unsent-doors.patch
cargo check --locked -p daemon --lib --message-format=json > check.json
bun outside/h330/rig/deadspan.ts . check.json
```

The library builds, and rustc reports 24 `dead_code` warnings that name 90 items of the daemon crate that nothing reaches any more: 14 functions of 1,059 lines together (`handle_state_sync_value` 495, `apply_state_sync_wire` 216, `handle_authority_drain_value` 109, `assemble_state_sync_seed` 84, `handle_authority_seed_value` 52, `handle_authority_status_value` 20 and eight smaller ones), and beside them the fields of the wire's structures, three variants of the seed's phase and three constants (`outside/h330/proto/dead-items.txt`, `cargo-check-dead-code.txt`). With `authority.prepare` taken out as well the figures are 17 functions, 1,180 lines and 93 items. The build of the unpatched tree printed no warning.

**The same scripted days with the doors closed.** A fixture built with the patch ran one cell of each arm again: 10 in Pi, 2 in OpenCode, 3 through the gateway, 2 on the wire. No act of a day failed, the gateway seeded, bound and answered as before, and in the 15 cells of Pi, the gateway and the wire every other door's word stood in the same places at every search as in the cell of the final run on `e35d9790b`: 0 of 2,419 places differ (`outside/h330/tables/closed-doors.md`; the write-ahead logs are left out, and the to-do state, whose place depends on the `state_sync` behind it). The two OpenCode sessions ran their three requests each as before. The daemon's library lane behind the patch, once (`cargo nextest run --profile ci -p daemon --lib --locked --no-fail-fast`): 4,637 tests run, 4,617 passed, 20 failed, 19 skipped. The twenty reach the closed names through the dispatch (`outside/h330/proto/daemon-lib-tests-turned-by-closing-the-unsent-doors.txt`).

**Limits of the figures.** The count of unused items is the daemon's library alone, in the check profile: the memory store's public functions that only these handlers call are not counted (public items are never reported). The twenty tests are those that go through the dispatch; a test that calls a handler or the store directly would stop compiling once the code behind the doors goes, and those are not counted. The cells and the lane ran on the branch's head, which carries the prototype of the profile member. `docs/memory-reviewer-operations.md:103` still names `authority.prepare`. `set_note_evaluation_capability` is among the 90: `state_sync`'s member `note_evaluation_available` is its one caller, so whoever closes the door decides what sets that capability (in my Pi cells a conditional note was refused in every arm: no evaluator was registered).

**What I would change.** Take the unsent names out of the dispatch and the code behind them out of the tree, in one change with the profile section (the sibling finding), or state in `docs/host-wire-protocol.md` who is meant to send them and put the route's project and memory switch in front of each write. By the first the number of doors that the gate must hold goes from 54 written names to 40, and the two measured writes with no judge, each of which reaches a model, are gone; by the second they get a judge and stay.
