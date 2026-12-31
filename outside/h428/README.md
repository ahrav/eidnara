# Outside seat h428 (explore, system): the bytes that are in no file

A measurement and a prototype of an outside seat of campaign eid-1, for the source's statement O3.3 ("transient-only
content stays with the host ..."), on the default branch at `0826bd0a30` (31 December 2026, host x86_64). No gate and
no lane runs anything under `outside/`, and nothing here lands with a ticket.

The seats before this one searched every file for the result of a tool that `retention.transient_tools` names, and
for a host's own records that a Find carries as candidates of `host_records` (seat h322: 0 of 2,249 searches). This
seat reads the one place none of them read: the memory of Eidnara's own processes.

## The rig (`rig/`)

- `memscan.rs`: a read-only scan of one process's memory for marker words. It reads `/proc/<pid>/smaps`,
  `/proc/<pid>/pagemap` (the present and the swapped pages alone, so that the scan allocates nothing in the target),
  `/proc/<pid>/mem`, and each memfd that the process holds open, data segment by data segment. For each mapping it
  says whether a core record of the process would hold it (the process's `coredump_filter`, the mapping's `dd` flag).
  It writes nothing into the target and signals nothing. Built with `rustc -O --edition 2021 -o "$S/memscan"
  outside/h428/rig/memscan.rs`.
- `mem-pi.ts`: one Pi session (the repository's e2e classes: `HermeticHostStack` with the direct-host fixture in
  release profile, `PiRpcClient` with the pinned Pi 1.10.0, the scripted provider). A listed tool `probe` returns a
  text with a word that stands nowhere else (`lr`) and `details` with another (`ld`); the model's first answer to the
  request that carried the result holds a third (`la`) and calls a tool with a fourth as its argument (`lg`). The same
  for a tool that is not listed (`ur`, `ud`, `ua`), a typed line (`ty`) and a word that is never sent (`nv`). The
  daemon is scanned before the first turn, behind the listed turn, behind the unlisted one, behind a typed one, four
  turns later, behind Eidnara's fold, three turns behind it, behind Pi's end, after idle waits (`H428_IDLE`), behind 3
  turns of another project's session and behind 30 more. Arm `L` lists `probe`; arm `U` lists nothing.
  `H428_ACTS=bench` runs the cost's workload alone: one typed line behind which the model calls a tool
  `H428_BENCH_STEPS` times, each a request and so a pass over a window that grows by some 16,000 characters a step.
- `mem-oc.ts`: the same acts in OpenCode 1.19.6 (`RustTestHarness`), with two project tools that take no argument;
  the first answer's call is a `bash` whose description holds the word. The daemon and `opencode serve` are scanned.
- `mem-gateway.ts`: `eidnara-host gateway` on the fixture daemon's data root, bound under version 2 with `memory`
  and `host_records`; one Find whose candidate holds a word in its field (`hc`), one in its key (`hk`) and one in the
  query (`hq`); then three Finds of `memory` (`mq` in the first query), 15 s, thirty Finds with other candidates, the
  gateway's end and a second gateway. The gateway and the daemon are scanned at each instant.
- `run-cell.sh`: one cell under `env -i`, with `HOME`, `TMPDIR` and the data root below the cell's own directory,
  which is removed behind the run. `bench.sh` to `bench6.sh` run the cost's sets, one cell after another;
  `gateway-durations.ts` reads the gateway's own `duration_us` out of its logs.
- `table.ts`: the tables over the reports, by harness. `table-bench.ts`: the table of the cost's cells.

One cell again, from the repository's root, after `cargo build --release -p daemon --example direct_host_fixture
--bin eidnara-host --features direct-host-fixture --locked`, `bun install --frozen-lockfile` and the builds of
`packages/shm-native`, `packages/opencode-plugin` and `packages/pi-plugin`, with `S` a scratch directory that holds
`memscan`:

```sh
outside/h428/rig/run-cell.sh "$S" c1 aaa001 L 30,120 "$PWD/target/release/examples/direct_host_fixture" label
H428_RIG=mem-oc.ts outside/h428/rig/run-cell.sh "$S" o1 oca001 L 5,15 "$PWD/target/release/examples/direct_host_fixture" label
H428_RIG=mem-gateway.ts H428_GATEWAY="$PWD/target/release/eidnara-host" \
    outside/h428/rig/run-cell.sh "$S" g1 gwa001 G 5 "$PWD/target/release/examples/direct_host_fixture" label
bun outside/h428/rig/table.ts "$S/out"
```

The tag (`aaa001`) is six characters of `[a-z0-9]` and goes into every word of the cell.

## What it found

On the default branch a listed tool's result stands in the daemon's memory in 18 to 20 copies behind its turn, in 5
to 12 behind the fold and behind the session's end, in 6 after 120 s idle, and in 0 files. A candidate's field
stands in the gateway's memory in 8 copies behind the Find's answer and through 15 s idle. Nearly all of these
copies are freed blocks that nothing cleared: an allocator that clears what it frees leaves 3 copies while the
window holds the result and 0 behind the fold, and 2 in the gateway, in two buffers that are kept from line to
line. The prototype on this branch (the allocator of `eidnara-host` clears what it frees, a block of 64 KiB or more by
giving its whole pages back to the kernel; the gateway's line buffer
and its input's buffer are cleared as each line is taken) reads 0 behind the fold, behind the session's end and
behind a Find's answer, for 4 to 10 percent more of the daemon's CPU time and 1 to 3 percent more time a step, with
a peak resident set 8 to 10 percent below the default branch's (6 runs a build at two windows).

## What stands here

- `tables/`: `pi.md`, `opencode.md` and `gateway.md`, the tables of each set of cells; `bench.md`, the cost.
- `records/reports/`: each cell's report. `records/*.tar.xz`: each cell's scans, with every hit and its 48 bytes of
  context on each side, the daemon's list of mappings at each instant, and the run's lines.
  `records/instrument.patch`: the allocator with a switch, as the cells labelled `+clear` ran it.
  `records/not-dumpable.patch`: the fixture of the one cell in which the daemon is marked as not dumpable.
  `records/checks.txt`: the last lines of each check of the prototype's tree.
- `requests/`: the requests to the lead as filed.
