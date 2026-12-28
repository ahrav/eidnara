# outside-h205: a scripted extractor that errs, through real Pi and OpenCode sessions

Research harness of the outside seat h205 (explore, fields) of the campaign eid-1, 28 December 2026. It stands on the
seat's own branch `eid-outside/eid-1/outside-h205-fields` and lands in no ticket's tree. Nothing under `src/`, `tests/`
or `scripts/` of this package reads it, and the package's `typecheck`, `lint` and `test` do not see it.

What it does. It types a corpus of 100 made-up statements, one a message, into a real Pi or OpenCode session of the
tree's end-to-end harness (`src/bedrock-peer`), answers each extraction request at the loopback Bedrock peer (`peer.says`)
rightly or with one kind of fault, then reads the capture queue, the stored rows and the `<project-memory>` block of a
new session's first request.

- `corpus.ts`: 40 rules, 20 corrections, 20 remarks, 10 retractions, 10 relayed sentences, and the right block.
- `model.ts`: the right extractor and the ways of erring (`WAYS`).
- `run.ts`: one run. `bun outside-h205/run.ts <pi|opencode> <way> <A|B|S> <out.json>`. A: the 40 rules under the way.
  B: the 40 rules read rightly, then the other 60 under the way. S: a script of steps from `H205_SCRIPT`.
- `one.sh`, `all.sh`, `script.sh`: the runs with the seat's environment. `H205_SCRATCH` names a directory of your own
  under `$TMPDIR`; `H205_FIXTURE` names a built `direct_host_fixture` (default: this checkout's release example).
- `table.ts`: the tables of way by kind from a directory of results. `overlap.ts`, `exempt.ts`: counts of shared content
  words over the corpus.
- `scripts/`: the scripted runs (`had-back`, `list-after-wrong`, `third-attempt`, `two-in-one`, `shapes`, `watch-*`,
  `eventual-*`). `H205_FOOTER=1` records the status lines of Pi's footer as well.
- `results/`: the tables as they were printed, and the raw result files of the seat's runs in one archive.

To run it again, from `packages/e2e-tests`, with Bun 1.3.14, Node 24 first on the PATH, the pinned OpenCode on the PATH,
the `shm-native` addon built and copied, and the plugins built (`bun run build` at the root):

    cargo build --release --locked -p daemon --example direct_host_fixture --features direct-host-fixture
    export H205_SCRATCH="$(mktemp -d "$TMPDIR/h205-XXXXXX")"
    outside-h205/all.sh "$H205_SCRATCH/out"        # 80 runs, 16 at a time, about 3.5 minutes on 96 cores
    bun outside-h205/table.ts "$H205_SCRATCH/out"

The findings and the tables stand in the seat's requests to the lead (`OUTSIDE-explore-*`).
