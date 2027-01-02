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
# E needs the pinned build unpacked under $H676_SCRATCH/contract and its digest in contract/digest.txt (README, "The
# contract release's pinned build"):
PATH=/opt/node/line-24/bin:$PATH bun outside/h676-faults/walkE.ts
```

Each walk appends one row to `rows.jsonl` (`H676_OUT` names another file): the ordered pair, each step with the words
that were answered, and three cells: the gap that the caller was told, whether an effect stands twice, whether a
deleted text came back. `rows.jsonl` here is the seat's own run of 2 January 2027 on `5636505c33`.

The power cut is the tree's own harness with a run of deletions:

```bash
cargo test --locked -p daemon --test deletions_behind_a_power_cut
EIDNARA_TEST_POWER_CUT_EVERY=1 cargo test --locked -p daemon --test deletions_behind_a_power_cut   # every state
```
