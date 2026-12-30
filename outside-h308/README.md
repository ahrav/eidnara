# The evidence of the outside seat h308 (explore, fields)

This directory is no part of the product and lands nowhere. It keeps what the seat measured with, on its own branch
`eid-outside/eid-1/outside-h308-fields`, because a seat's host is ended with its files. The findings and the result
table stand in the campaign's requests (`OUTSIDE-explore-*.md`).

The bet: sixty marked preferences of one person, each beside a team rule on the same subject, followed as tainted
data: the made-up word is the taint, a road is a flow, each reading surface of another person is a sink, and the
label is the stored triple of `author`, reader set and `applies_to`. The base is the default branch at `4b1fc29ab`.

## What is here

- `../crates/daemon/src/outside_h308_tests.rs`: the roads on the daemon's own handlers (capture with the tree's
  scripted extractor, and `kernel.commit` as the memory tool sends it), 26 roads, one store a pair, six sinks a
  reader; and six of the roads once more with all sixty pairs in one store (`H308_ONE_STORE`). It is a child of
  `memory_auto_delivery_tests.rs` and does nothing without `H308_OUT`.
- `gateway.ts`: the roads of the real build's gateway against one fixture daemon: the seeding mode with `author` and
  `own` given or left out, a mover that reads her memory through the contract and writes it into a team's
  workspace, and readers under versions 1 and 2, with a `reach`, and in the tool mode.
- `table.jq`, `row.jq`, `one.jq`: the counts of a run as lines of a table. `shares.ts`: what the words alone tell of
  a row (`runs/shares.md`).
- `runs/handlers-tip`: the 18 roads on the unchanged tip, from the program's first form, whose records say `Hers`
  where the later ones say `AppliesToHer` or `WrittenByHer`. `runs/handlers-off`, `runs/handlers-on`: 26 roads on
  this branch with the prototype's switch off and on, the six one-store roads (`one-store-r*.json`), and for the
  first pair of each road the whole block of each reader (`r*-blocks.txt`). `runs/gateway`: the gateway's roads,
  switch off and on.

## The prototype on this branch

In `crates/daemon/src/kernel_routes/commit.rs`, behind the environment variable `EIDNARA_H308_MARK` of the daemon's
process: a memory of the workspace that an agent writes on a route that names a person keeps that person as
`applies_to`; such a row is changed and retired from that person's routes alone; a row of the project is changed
from a named route only by a write that says it is the project's (the member `for_project` of a decision's spec);
a fold joins two rows of equal `applies_to`. A retirement carries no spec, so a named route's retirement of a row
of the project stays as the default branch has it. In `crates/daemon/src/memory_capture.rs`, behind the same
variable: a row of the workspace that applies to the route's person is hers to change by a typed word, so her
correction takes her agent's note along, as a correction does where nobody is named. Without the variable the
route and capture answer as the default branch does, and the route reads the member `for_project` without using
it.

## To repeat a run

On x86_64 Linux with Rust 1.98, Bun 1.3.14 and Node.js 24 first on `PATH`, from the repository's root:

```bash
H308_OUT=<dir> H308_N=60 H308_ONE_STORE=1 cargo test -p daemon --lib --locked h308_ -- --test-threads 30
EIDNARA_H308_MARK=1 H308_OUT=<dir> H308_N=60 H308_ONE_STORE=1 cargo test -p daemon --lib --locked h308_ -- --test-threads 30
for r in <dir>/r*.json; do jq -r --arg m "her marker" --arg who ben --arg word qavo -f outside-h308/row.jq $r; done
for r in <dir>/one-store-*.json; do jq -r -f outside-h308/one.jq $r; done
bun outside-h308/shares.ts

cargo build -p daemon --bin eidnara-host --locked
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked
TMPDIR=<a short scratch path> bun outside-h308/gateway.ts <dir> off 60
TMPDIR=<a short scratch path> bun outside-h308/gateway.ts <dir> on 60
```

The handlers' run takes about 45 seconds on a 96-core host and the gateway's about 70 seconds. The gateway's
program starts a fixture daemon on a data root of its own under `TMPDIR`, with a configuration directory of its
own, ends it and removes the root.
