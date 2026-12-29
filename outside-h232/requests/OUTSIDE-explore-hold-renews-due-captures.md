OUTSIDE explore: a search rebuild's hold takes every captured text that is past its 30 days for 30 days more, so behind a restart the sweep ends 0 of 93 (88 of 93 with the projection off)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h232 (explore, system), host x86_64 (`uname -m`), 29 December 2026. Build: the default branch's tip `ba46d9455779fb2c7b0469fa9c33a35ba46bbba5`, release profile: `cargo build --release --locked -p daemon --example direct_host_fixture --features direct-host-fixture`, started by the e2e package's `HermeticHostStack` with `--query-route production --local-embeddings-manifest` over the payload of `bun run payload:release` (payload-manifest digest `1f67114c9fd8...`), so the daemon runs the search lifecycle owner and the embedding lane of the product. Harnesses: real Pi 1.10.0 (RPC mode) and OpenCode 1.19.6 with the plugins built from the tip. Models: the e2e package's scripted loopback peers. Daemon's user file: `{"memory_reviewer":{"enabled":true,"model":...},"source_capture":{"enabled":true}}`. My proxy stood before the first start; nothing left the host.

**What a person is told.** README, l.627: "Where you turned `memory_reviewer.enabled` on, turn it off first and leave it off for 30 days: its reviews read what you said from the store of sources, which keeps it that long". The code says the same of one capture (`HARNESS_CAPTURE_RETENTION_MS`, `crates/daemon/src/harness_sources.rs:883`, 1300: "owned for [`HARNESS_CAPTURE_RETENTION_MS`] from `observed_at`") and of a hold (`crates/kernel/src/source_hold.rs:45`: "An unreleased hold blocks artifact reclamation until expiry or explicit release, so a longer deadline is refused rather than pinning the corpus for years").

**The run.** The state is the end of my simulated day (one Pi and one OpenCode session of one project: a typed rule, a file read, a note, a memory of the agent's tool, a correction, a fold, the session review, then a second session each): the Kernel holds 93 captured sources (`evidence_meta`, class `harness_capture`) and 37 canonical rows. Two equal copies of that stopped state, each on a data root of its own, each started once so that it serves, then ended by SIGTERM. In each stopped root I set every time 31 days back that the store of sources counts by: `evidence_meta.retain_until` of the 93 rows, and the expiry of every source hold (`capture_pins.expires_at`, `capture_pin_refs.expires_at`). No clock of the machine was changed. Then the same build was started again on the same root, in place, once with the search projection as before (lab d5) and once without it (lab d6, the same fixture with no `--query-route production`). A read-only connection counted every 15 s (`~/research/outside/lab/steps/a20-expire-inplace.ts`):

```
d5, search projection on
aged   {"captures":93,"due":93,"retired":0,"live_holds":0,"pinned":0}
0s     {"captures":93,"due":93,"retired":0,"live_holds":0,"pinned":0}
15s    {"captures":93,"due":93,"retired":0,"live_holds":1,"pinned":118}
30s    {"captures":93,"due":93,"retired":0,"live_holds":1,"pinned":118}
...    (the same line every 15 s)
225s   {"captures":93,"due":93,"retired":0,"live_holds":1,"pinned":118}

d6, search projection off
aged   {"captures":93,"due":93,"retired":0,"live_holds":0,"pinned":0}
30s    {"captures":93,"due":93,"retired":0,"live_holds":0,"pinned":0}
45s    {"captures":93,"due":93,"retired":88,"live_holds":0,"pinned":0}
...    (the same line every 15 s)
225s   {"captures":93,"due":93,"retired":88,"live_holds":0,"pinned":0}
```

The daemon's log of d5, 5 s behind its start (04:56:55):

```
2026-12-29T04:57:00Z daemon: search lifecycle rebuild required: CatchUpHoldLost
2026-12-29T04:57:00Z daemon: search lifecycle rebuild completed: attempt=rebuild-search-projection-2 consumer=search-projection-2 cause=CatchUpHoldLost target=176 elapsed_ms=205
```

and its `capture_pins` behind the stop:

```
source_hold search-projection-2  created 2026-12-29 04:57:00  expires 2027-01-28 04:57:00  released -  live_refs 118
```

while the 93 captures' `retain_until` stand between 2026-12-28 04:25:54 and 04:29:05. The family that this rebuild wrote holds 84 occurrences of class `messages` and 9 of `raw_tool_spans` (93, every capture again), with their text in `payloads.bytes`, in the full-text index and as vectors: the typed rule's sentence stands in 2 captured messages and 3 captured tool outputs and replies there, as at the day's end.

So: with the projection off, the sweep ends 88 of the 93 due captures between 30 and 45 s behind the start (the 5 that stay are captures that a stored memory cites, as seat h187 saw). With the projection on, the rebuild that every restart brings (`docs/search-projection.md`, l.150: "Kernel source holds belong to one lease, so a daemon restart followed by any commit rebuilds the projection under a fresh capture") runs first, takes a hold of 30 days over every live descriptor, the 93 due ones among them, and the sweep ends none. The same showed on a copy that was restarted at another path with only `retain_until` moved (lab d: `harness_capture` 106 rows, 93 due, 0 retired behind 150 s and a readers' pass). A daemon that is started at least once in 30 days therefore never ends a captured text while its projection stands; each start moves the end 30 days on.

**Where it stands in the code.**
- `crates/kernel/src/source_hold.rs:264` `descriptor_rows_sql` with `unreferenced_evidence_sql` (l.299): a hold's census is every live source descriptor with its evidence; it does not read `e.retain_until`.
- `crates/kernel/src/local_file.rs:523` `EXPIRED_UNPINNED_SQL`: the sweep passes over a capture that an unreleased, unexpired hold pins, whenever that hold was taken.
- `crates/daemon/src/memory_reviewer/lifecycle.rs:335` `kernel_slice` calls `expire_harness_captures` on the lifecycle's sample (`SAMPLE_INTERVAL`, 30 s), so behind a start the lifecycle owner's rebuild (5 s here) is always ahead of it.
- The tree's own test of an expiry beside a projection, `a_rebuild_and_a_copy_behind_an_expiry_hold_nothing_of_its_text` (`crates/daemon/tests/workspace_lifecycle/evidence.rs`), sweeps at a time to come and rebuilds afterwards. No test takes the order that a restart has: the rebuild first.

**The smallest test that lays the state and fails at the tip** is on my branch `eid-outside/eid-1/outside-h232-system` (commit `b059f198c`, one file, 18 lines, no fix): `a_capture_past_its_deadline_ends_behind_a_rebuild_of_that_day` in that same file plants a capture observed 31 days ago with the file's own `capture`, lets the file's `Scene` rebuild today, and asks the sweep of the same hour for 1 retired capture:

```
$ cargo test --locked -p daemon --test workspace_lifecycle evidence::
test evidence::a_capture_past_its_deadline_ends_behind_a_rebuild_of_that_day ... FAILED
assertion `left == right` failed: the capture a day past its deadline
  left: 0
 right: 1
test result: FAILED. 8 passed; 1 failed; 0 ignored; 0 measured; 71 filtered out; finished in 1.41s
```

The expected 1 is the documents' 30 days and the control d6; the other 8 tests of the module pass beside it. `cargo fmt --check -p daemon` is clean. I ran no other check of the repository on the branch: it holds a test that is red on purpose and is no change to land.

**What I would change.** One rule: a hold keeps what was alive when it was taken and renews nothing that was due before it began. In `EXPIRED_UNPINNED_SQL` that is one more term on the pin (`p.created_at <= e.retain_until`), which turns the test green as it stands: the family then meets a retired source at its next catch-up and writes its tombstone, as it does behind a session's delete. Beside it, the hold's census can leave out a capture whose `retain_until` has passed, so that a rebuild does not write a due text into a new family and its seed at all. The README's sentence then holds as written.

**What this leaves unestablished.** One state, two labs, 225 s each; the stamps were moved in a stopped root, where a real store reaches day 31 by itself. The fixture host with the production query route stood in for the installed daemon; the lifecycle owner, the Kernel and the sweep are the daemon's own code. I did not run a daemon through a hold's own expiry without a restart: there the next sweep can come ahead of the rebuild, and whether it does is not measured. The 14 days that the collector gives an object behind its retiring commit (seat h187) come on top and were not run. Evidence on this host: `~/research/outside/evidence/lab-out/d5/20.ts.json`, `d6/20.ts.json`, `cells/d5.json`, `cells/d6.json`.
