# Seat h249 (outside, explore, fields): cancelled halfway, then asked again

The rig and the raw tables behind the requests `OUTSIDE-explore-table-1`, `OUTSIDE-explore-table-2`,
`OUTSIDE-explore-attempt-keyed-writes` and `OUTSIDE-explore-delete-cancel-says-nothing`. This directory is a seat's
measurement and belongs to no tree that a ticket lands.

Run on 29 December 2026 on x86_64 Linux (96 cores) against the default branch's tip `532923fca`, debug build:
`cargo build --locked -p daemon --bin eidnara-host`, the fixture daemon by
`cargo build --locked -p daemon --example direct_host_fixture --features direct-host-fixture`, and for the two Bun
drivers the addon by `cargo build --release -p shm-native --locked` copied to `packages/shm-native/shm_native.node`.
The scripts read the seat's scratch directory from `~/research/outside/scratch-path.txt` and their own files from
`~/research/outside/`; `lib.sh` names the checkout.

- `lib.sh`: the daemon under a data root of its own, the read-only look into the kernel store, the cut of a caller.
- `lines.sh`: Bind, `reach`, `end`, `write` and `capture` on one gateway, asked again and cut (`results/lines.txt`).
- `sweep1.sh`: the five commands, the caller stopped and ended at a swept delay (`results/sweep1-caller-cut.tsv`).
- `sweep2.sh`: the five commands, the daemon ended at a swept delay and started again (`results/sweep2-daemon-cut.tsv`).
- `tool.ts`, `sweep3.sh`: the plugin's memory tool and mark command under the cancel key, an ended process and an
  ended daemon (`results/sweep3-tool-tip.tsv`; `results/sweep3-create-behind-the-change.tsv` for the create behind
  the commit on this branch).
- `module.ts`, `sweep4.sh`: the note facade under the same cuts, and a session's delete (`results/sweep4-note.tsv`).
- `stalled.sh`, `stalled2.sh`, `stalled2-tip.sh`: a daemon that stands still while the caller gives up
  (`results/stalled*.txt`; `stalled2-tip.sh` ran on the tip's `execute.ts`).
- `seed-big.sh`, `cancel-delete.sh`: a delete of 1,500 memories ended by a signal (`results/cancel-delete.txt`).
- `rows.ts`: a project's rows as the plugin's kernel client reads them.

Columns of the sweeps stand at the head of each script. An effect is counted as rows of `decisions` in the kernel
store whose text holds the trial's made-up word, `all|live`.

`harness-twice.test.ts` runs the second ask in the two real harnesses with the suite's rig (a real Pi in RPC mode and
a real OpenCode, the suite's mock provider, the plugin's built bundles): one create in one turn, the same create in
the next. `results/harness-twice-tip.txt` is its run on bundles built from the tip's `execute.ts`,
`results/harness-twice-behind-the-change.txt` on bundles built from this branch.

`harness-cancel.test.ts` presses the cancel key of each real harness (Pi's RPC command `abort`, OpenCode's
`session.abort`) on a create whose request waits on a stopped daemon, lets the daemon go on, and asks again in the
next turn; it prints what the next request to the model holds of the cancelled call
(`results/harness-cancel-tip.txt`, `results/harness-cancel-behind-the-change.txt`).

`bench-create.ts` times one create on the tip's `execute.ts` (a copy beside the changed file, `execute.tip.ts`, made
for the run and removed) and behind the change, by turns, at three project sizes (`results/bench-create.txt`). It is a
microbenchmark and stays here. `results/id-named.txt` is the cancel key swept over creates behind the second commit:
the lost answer names the id, and a `get` of it tells whether the create stands.

`results/harness-behind-the-final-code-commit.txt`: the two harness tests, `memory-epoch-opencode`, `memory-epoch-pi`
and `rust-fm-oc-5` on bundles built from the last code commit of this branch.
`results/tree-capture-tests-at-this-head.txt`: the tree's own `daemon-restart-pi.test.ts` and
`typed-capture-pi.test.ts`, run once at this head for the table's row of a typed rule.
