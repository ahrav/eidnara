# Seat h313: was there one order?

Research of an outside seat of the campaign eid-1 (explore, system; 30 December 2026, tip `6fef0fdd4`). It lands
nowhere. The seat's requests to the lead hold the findings; this directory holds what they stand on.

## What is here

- `rig/lib.ts`: the roads. One fixture daemon on a data root of its own; the plugins' own tool body and mark command
  over their kernel client (`rig/pcaller.ts`, one process a caller); `eidnara-host gateway` and `gateway --tools` over
  their standard streams; the operator's `gateway --seed` and `workspace erase-record`.
- `rig/run.ts`: plays histories of four to eight callers and records each call and answer with its start and end.
  `rig/bulk.sh` plays the kinds side by side, each on a daemon of its own.
- `rig/check.ts`: a model of the memory and a search for one order of the calls that explains every answer; for a
  history without one, the first answer behind which none is left and the shortest cut that a greedy walk finds.
  `--lines` prints a cut as one line, `--strict` holds a command that said "nothing was written" to its word.
- `rig/repro-get.ts`, `rig/repro-erase.ts`: the two reproductions that need no checker.
- `rig/explore.ts`: one sequential walk that prints what each road answers.
- `plants/`: two planted faults as patches of the plugin's tool (a repeat that writes twice; a write acknowledged
  ahead of its commit). The checker finds each in every history played with it.
- `prototype-*.patch`: the prototypes, each against the tip. For the `get`: `prototype-get-one-read-refined.patch`
  (the form to read; `prototype-get-one-read.patch`, `prototype-get-behind-an-erase.patch` and
  `prototype-get-refined.patch` are its earlier forms). For the erase's marker: at the gateway
  `prototype-read-behind-an-erase.patch`; in the daemon `prototype-daemon-read-one-state.patch`,
  `prototype-daemon-erased-row-at-no-as-of.patch` and, with the paged read, `prototype-daemon-erased-row-in-no-read.patch`.
- `results/`: the checker's output for every batch (`*.check.txt`, `*.lines.txt`) and the reproductions' output.

## To run it

```sh
cargo build --release --locked -p daemon --bin eidnara-host
cargo build --release --locked -p daemon --example direct_host_fixture --features direct-host-fixture
cargo build --release --locked -p shm-native && cp target/release/libshm_native.so packages/shm-native/shm_native.node
export PATH=/opt/node/line-24/bin:$PATH H313_SCRATCH=$(mktemp -d "$TMPDIR/h313.XXXXXX")
cd outside/h313/rig
./bulk.sh tip 20000 200 200 200 100 100        # no kill, kill, repeat, one road, one road with the kill
bun check.ts --quiet "$H313_SCRATCH"/tip/*.json
bun repro-get.ts rg 300 2
bun repro-erase.ts re 200 more
```

`H313_BIN` names another directory with `eidnara-host` and `examples/direct_host_fixture` (a prototype's build);
`H313_PLUGIN_SRC` names another copy of `packages/opencode-plugin/src` (a prototype's or a planted fault's). A copy has
to stand beside `src`, so that its imports resolve.

## What it does not do

It plays the fixture daemon and not an installed payload, the plugins' tool body and not a harness with a scripted
model, `mark_stale` alone among the marks, and no merge, dispute or project delete. A seed fixes the calls and not
their timing, so a history is read from its file and not played again from its seed.
