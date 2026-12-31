# Outside seat h407 (use, ergonomics), campaign eid-1: the morning after

This directory stands on the seat's own branch (`eid-outside/eid-1/outside-h407-ergonomics`) and is no part of any tree
that lands. It holds the rig and the records that the seat's requests (`~/requests/OUTSIDE-use-*.md` on the seat's
host, copied under `requests/`) cite. No test and no benchmark of the repository stands here, and no gate runs it.

The bet (the seat's own, of 04:59 UTC on 31 December 2026, for the source's statement O2.6): what each act of a
workspace's life leaves for an operator who was not at the terminal when it was typed. A first operator takes the
workspaces of one data root through their lives with `eidnara-host workspace archive`, `restore`, `export`,
`erase-record` and `delete-memory`, each order under an `--operator` name of its own, and closes the terminal. A second
operator comes to the data root with the README and `docs/portable-contract.md` alone and asks which workspaces it
holds, what state each is in, what was done to each, under which name and when, whether the neighbour was touched, and
which workspace an exported file belongs to. Release build of `origin/main` at
`abd710e55c590ff6dfe68aa80c9acd2e256b50ca` on an x86_64 host. No harness and no model: daemons of the build under data
roots of the seat's own, memories made with the README's seeding statement.

## What stands here

- `rig/host.sh`: the operator's `eidnara-host` under one data root of the seat's own, with a home, a configuration
  directory and a temporary directory of the seat's own (`EH` names another program: the prototype's).
- `rig/seed.sh`: memories by the README's seeding statement, each with a made-up word of its workspace.
- `rig/t.sh`: one record: who typed, the line as typed, both streams, the exit status, the wall time.
- `rig/first.sh`: the first operator's eleven orders and the new memories behind a delete. `rig/morning.sh`: the second
  operator's lines for the seven questions. `rig/morning2.sh`: the second operator's own orders under another name.
  `rig/morning3.sh`: yesterday's lines typed again as they stood.
- `rig/find.sh`: one gateway, one Bind and one Find of a workspace, as a host reads it.
- `rig/near.sh`: the neighbours as they stand: `workspace show` of both, and a SHA-256 over the lines of a text dump of
  the Kernel store that hold a neighbour's marked word or object id. `rig/truth.sh`: the count of a word in the files
  of the data root. `rig/ledger.sh`: what the Kernel store holds of the orders, read with `sqlite3` from a copy.
- `rig/second.sh`: every line once more on a fresh data root. `rig/control.sh`: the neighbours' rows with no order at
  all. `rig/replay.sh`: the second operator's looks with the prototype's program and daemon over the second data root.
  `rig/reach.sh`: the prototype's list for a memory kept for one person and for a corrected memory. `rig/cost.sh`: the
  wall time of a look, the default branch's build against itself and then the prototype's.
- `rig/install.sh`, `rig/cli.sh`: the README's Install block behind its build steps, and the installed product's
  `eidnara` under the first data root. `rig/checks.sh`, `rig/checks2.sh`: the checks of the prototype's commit.
  `rig/table.sh`: a log as the table requests hold it.
- `out/`: the first pass (`acts.log`, `morning.log`, `cli.log`, `seed.log`, `near.log`, `truth.log`, `ledger*.txt`,
  the file that the export wrote, the logs of the checks, the summary of the test run that the seat stopped). `out2/`:
  the second pass, `replay.log` with the logs of the two earlier builds of the prototype beside it, `reach.log`.
  `out3/`: the control. `out4/`: the cost.
- `requests/`: the seat's requests as filed, with the lead's answers that stood at the seat's end.

The first pass was typed a group of lines a call, in the order of the logs; the second pass is `rig/second.sh` whole.
The Kernel store was read from a copy of its three files, never in place.

## The prototype

One commit on this branch ahead of this directory: "Prototype: workspace show prints the orders that changed a
workspace, each with its operator and its time". It adds `Envelope::operator_erasures` to
`crates/kernel/src/envelope.rs`, `orders_in` to `crates/daemon/src/kernel_routes/archive.rs`, the members `orders` and
`earlier_orders` to the answer of `kernel.project.show` (`crates/daemon/src/kernel_routes/show.rs`,
`docs/host-wire-protocol.md`, Section 7.19) and to the operator's line (`crates/portable-gateway/src/show.rs`), two new
tests and three changed ones in `crates/daemon/tests/workspace_lifecycle/`, and sentences of `README.md` and
`docs/portable-contract.md`. It is a text for the lead to weigh and opens no pull request.

## To play it again

```bash
export PATH=/opt/node/line-24/bin:$PATH
S=$(mktemp -d "$TMPDIR/h407.XXXXXX")      # then write $S into the rig's files in place of the seat's scratch path
bun install --frozen-lockfile && cargo build --release -p daemon --bin eidnara-host --locked
bun run --cwd packages/shm-native build:native && bun run build && bun run inputs:fetch && bun run payload:release
mkdir -p $S/rig $S/out $S/t $S/home/.local $S/p/proj $S/p/pnear $S/x $S/cfg-a $S/cfg-b; mkdir -m 700 $S/a $S/b
git init -q $S/p/proj; git init -q $S/p/pnear
head -c -1 packages/host-linux-x64-gnu/payload-manifest.json | sha256sum | cut -d ' ' -f 1 > $S/digest.txt
rig/host.sh a start --payload-dir $PWD/packages/host-linux-x64-gnu --payload-manifest-digest $(cat $S/digest.txt) < /dev/null
for spec in "w-stand - 4 stand" "w-back - 4 back" "w-out - 4 out" "w-erase - 4 erase" "w-gone - 4 gone" \
  "w-again - 4 again" "w-near - 5 near" "any $S/p/proj 4 proj" "any $S/p/pnear 3 pnear"; do rig/seed.sh a $spec; done > $S/out/seed.log
rig/near.sh "N00 before any act"; rig/first.sh; rig/host.sh a stop
rig/truth.sh T01 opr-ann opr-bob opr-cyd opr-dee opr-eve opr-fay opr-gus opr-hal opr-ida opr-jon opr-kim; rig/ledger.sh L01
rig/morning.sh; rig/morning2.sh; rig/morning3.sh
rig/second.sh                                # the same on data root b
# the prototype: build this branch's first commit, then
bun scripts/build-host-payload.ts --release --out $S/proto-payload && rig/replay.sh
for r in a b; do rig/host.sh $r stop; done
```

## Limits

One host, one build of the default branch and one of the prototype; each line twice; workspaces of at most 5 memories
(one of 600 for the prototype's cost), no correction and no principal; search not set up, source capture and memory
review off; no harness session. "The next morning" is a closed terminal and a daemon stopped and started; no clock was
changed.

## A sentence of the prototype's commit that does not hold

The message of the prototype's commit says that an operator "could not ... tell a deleted workspace from an id never
written". The default branch has one line that tells them apart: `workspace export` counts the erased texts of an
archived workspace in its line (`"erased":4` for the deleted workspace of this run, 0 for the id never written;
`out/morning.log`, records M6-*). The seat saw it behind the push, so the message stands as it was pushed and this
paragraph stands beside it; the requests carry the correction of 06:27 UTC.
