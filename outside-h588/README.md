# The outside seat h588's measurement (explore, fields; for the source's statement O2.4)

This directory stands on the branch `eid-outside/eid-1/outside-h588-fields` alone. It is no part of the product, no
gate runs it, and it lands nowhere. It holds the drivers of the seat's runs of 1 and 2 January 2027 and their rows, as
the campaign's lead asked for them on the branch. The findings are the requests `OUTSIDE-explore-*` of the seat.

The paths in the drivers are those of the seat's host (`/data/tsw/tmp/h588.M4aabc`, a scratch directory of its own;
x86_64, 96 cores). Change `S` and `BIN` in `drv/gw.ts`, and the paths in `drv/host.sh`, to run them elsewhere. Every
run needs Bun 1.3.14 and a release build with its payload, by the README's Install block. No run asks a model.

## What was measured

The time between a taking-back and the last answer that still holds a record of the taken-back workspace, on
`eidnara-host gateway` under version 2 of the portable contract, with a data root and a daemon of the seat's own.

- `drv/seed.ts <root> <workspace> <count> <marked> [principal] [prefix]` writes a workspace through the contract's
  own `write`: `count` fillers and `marked` records that hold the word `zorvath`. The store of the runs: `ws-big`
  (32,000 fillers, 3 marked), `ws-arch` (2,000 and 3), `ws-team` (1 and 1).
- `drv/gap.ts <root> <out> idle,queue,onway,reads,second,close,kill [binary]`: a gateway of `bob` reaches `ws-big`
  under the alias `team`; lines ahead of an `end`, the `end` and four lines behind it go in one write. Rows in
  `out/tip-run1`, `out/tip-run2` (the tip `bdb3ad08b4`, twice), `out/proto-run1`, `out/proto-run2` (the prototype
  ahead of a rename for a lint) and `out/proto-final` (the prototype as committed, `7c369407d1`).
- `drv/gap2.ts <out> archive,daemon,switch`: the operator's archive and restore under two gateways that ask on; a
  stop, a start and a restart of the daemon under an idle and a busy gateway; the user's memory switch turned off
  under two gateways. Rows in `out/tip-archive` and `out/tip-daemon`.
- `drv/summ.ts <run>...` and `drv/summ2.ts <archive run> <daemon run>` print the median and the worst of each figure:
  `out/summary-tip.txt`, `out/summary-prototype.txt`, `out/summary-archive-daemon-switch.txt`.
- `drv/proto-cases.ts` prints the answers of the tip's gateway and of the prototype's to the three cases that decide
  the prototype (a line of two sources, an `end` that ends nothing, two `end`s in a row): `out/proto-cases.txt`, its
  lines cut at 330 characters. `drv/case1-count.ts` counts the results of each source in the first case.
- `drv/trail-smoke.ts` and `drv/trail-cost.ts <binary> <out file>`: the gateway's log with the trail's switch off and
  on, and the `duration_us` of 3,000 Reads and 300 Finds a round, five rounds each of off, on and off again:
  `out/trail-cost.jsonl`. `trail-cost-test.rs` is the in-process measurement as it stood in `serve.rs` at `14d97a2e48`.
- `drv/reads-batch.ts` with `drv/store-rows.sh` ahead of it and behind it: the row count of every table of the two
  stores around 200 Finds and 200 Reads (`out/store-rows-before.txt`, `out/store-rows-after.txt`, which are equal).
- `walk/outside-h588-archive-pi.test.ts`: a Pi session on a daemon of the built payload, a scripted model, and the
  operator's archive under the open session. Copy it into `packages/e2e-tests/tests/` and run it there with
  `EIDNARA_E2E_PAYLOAD_DIR=<checkout>/packages/host-linux-x64-gnu bun test tests/outside-h588-archive-pi.test.ts`.
  Its printed lines of four runs: `out/walk-pi-run2.txt` to `out/walk-pi-run5.txt` (run 3 seeds the rule under the
  lineage `memory_capture`; runs 4 and 5 also ask the session's search with no source named and of `session`).

## Limits

One host, one store size for the gap (a Find of 74 ms over 32,003 records), 3 to 30 repetitions a row, the driver's
own monotonic clock at the arrival of an answer's bytes. The same build run against itself differed by at most 3.1
percent in a median. What no run made: a fold of the Pi session's history, a line of `<project-memory>` for the
seeded rule, a `write` or a `capture` ahead of an `end`, version 1.

## Added behind the first commit of this directory

- `drv/gap.ts` with `H588_END=binding` in its environment writes an `end` that names no source, which ends the
  binding, and with `H588_SIZES=1,16,64,1000` takes its queue sizes from there. Rows: `out/tip-binding-end` and
  `out/proto-binding-end` (78 repetitions each, 312 lines written behind the `end`, none with a record), summary
  `out/summary-binding-end.txt`.
- `drv/archive-line.ts` prints, word for word, what a gateway that stands answers to a Find written behind an
  archive's exit and behind the restore.
- `mut/mutate.ts <name>` plants one of five wrong builds of the prototype in the working tree, and `mut/run.sh` runs
  the three tests of `crates/daemon/tests/portable_gateway/end.rs` against each and restores the tree. `mut/run.log`
  holds the run of 2 January: no `end` counts (the tip's way) fails two of the three, an `end` that counts by its
  source alone fails the second, a whole line shed fails the first and the third, the first `end` alone fails the
  third, and a Read ahead that is read fails the first.
