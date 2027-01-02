# Outside seat h676 (attack, faults): two faults at a time

Not for a ticket's tree: this directory stands on the seat's own branch `eid-outside/eid-1/outside-h676-faults` alone.

The walks drive a real `eidnara-host` daemon process of this checkout's debug build (a development payload, as
`crates/daemon/tests/support/held_calls.rs` makes one) under a data root of their own, through `eidnara-host gateway`
on standard input and output under version 2 of the portable contract and through the operator's `workspace`
commands. No model is asked: on the capture road (`walkP.ts`, `walkP2.ts`) a scripted function stands in the host's
place and answers each `work` with one rule for each user message, quoted whole.

```bash
cargo build --locked -p daemon --bin eidnara-host
export H676_SCRATCH=$(mktemp -d "$TMPDIR/h676.XXXXXX")   # a short path: a data root is at most 84 bytes
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walk.ts      # B, H: receipts, kills inside a start and a stop
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkA.ts     # A: the first answers behind a start
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkA2.ts    # A: a standing record, also under a file-size limit
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkF.ts     # F: erase and delete around a kill
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkP.ts     # P: capture with a scripted model
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkP2.ts
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkT.ts     # T: an old gateway at a held, dead or new daemon
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkI.ts     # I: the hand-over's import around a kill
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkP3.ts    # P8, K1: another host session; what a kill inside a start leaves
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkC.ts     # C: memory off and on around a deletion and a kill
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkD.ts     # D: a start behind a kill with no room for the store's copy (needs strace)
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkD3.ts
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkN.ts     # N: a start behind a kill under a low limit on open files
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkL.ts     # L: lifecycle commands that race behind a kill
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkR.ts     # R: one failed read (EIO) inside a start (needs strace)
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkR2.ts    #    by the read's place, both stores, behind a stop and a kill
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkR3.ts    #    kernel.sqlite, reads 1 to 16
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/replay-failed-read.ts "$H676_SCRATCH/rr" kill 2   # one case, with every word (replay-*.txt)
H676_SOAK_SEED=2 H676_SOAK_SECONDS=240 PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/soak.ts    # soaks: one line each
H676_SOAK_SEED=21 H676_SOAK_SECONDS=240 PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/soak2.ts  # in soak.jsonl, soak2.jsonl,
H676_SOAK_SEED=51 H676_SOAK_SECONDS=200 PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/soak3.ts  # soak3.jsonl under ~/research/outside/h676
# E needs the pinned build unpacked under $H676_SCRATCH/contract and its digest in contract/digest.txt (README, "The
# contract release's pinned build"):
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkE.ts
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkE2.ts
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkE3.ts
```

Each walk appends one row to `rows.jsonl` (`H676_OUT` names another file): the ordered pair, each step with the words
that were answered, and three cells: the gap that the caller was told, whether an effect stands twice, whether a
deleted text came back. `rows.jsonl` and the three `soak*.jsonl` here are the seat's own runs of 2 January 2027 on `5636505c33`; five of the 58 rows are errors of the seat's own harness and are named so in its table.

The power cut is the tree's own harness with a run of deletions:

```bash
cargo test --locked -p daemon --test deletions_behind_a_power_cut   # three tests: deletions, deletions behind SIGKILL, capture
EIDNARA_TEST_POWER_CUT_EVERY=1 cargo test --locked -p daemon --test deletions_behind_a_power_cut   # every state
```

The walks R found the one case that fails: one failed read of `kernel.sqlite` inside a start is answered as a store
this build cannot use. Two failing tests of it stand in `crates/daemon/tests/portable_gateway_start_read_fault.rs` on
this branch: `cargo test --locked -p daemon --test portable_gateway_start_read_fault -- --test-threads 1`.

`walkS.ts` (needs strace) refuses every read of the kernel store's file, and then of its log, for four seconds while
the daemon serves: each answer for a record that stands is its content or `unavailable`, and the same daemon serves
again once the fault is lifted.
