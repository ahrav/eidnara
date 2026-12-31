# Outside seat h401 (explore, system; statement O4.4)

The three names of a joint test result (host revision, Eidnara build, contract version) as the built system writes
them in its kinds of result: the conformance suite's report, the comparison's manifest and report, the isolation
target's records and the gate's object. Default branch read at `62b482c810`, host x86_64, 31 December 2026.

## What stands here

- `k2-trial.ts`: one trial run of `eval:compare` by its own `main`, with the scripted model and the invented harness of
  the repository's tests; the checkout, the fixture, the scoring steps and the isolation target are the real ones.
  `PATH=/opt/node/line-24/bin:$PATH bun outside/h401/k2-trial.ts <a fresh directory> <--out> [arguments of eval:compare]`
- `k2-opencode.ts`: the same with a real host, the repository's OpenCode harness file and the means
  `none,keyed,eidnara`; it needs the shared-memory addon (`bun run --cwd packages/shm-native build:native`), the
  release fixture and OpenCode 1.19.6.
- `arm-start.ts`: what an arm with Eidnara starts as its daemon, with a file of the seat's own as the fixture.
- `../../crates/portable-conformance/tests/outside_h401_names.rs`: the suite's report on the scripted provider (release
  directory and version 2's) and on the pinned build of release 1, written out where `H401_OUT` names a directory.
- `records/tip/`: the records of the runs at `62b482c810`. `k1-*.json` are conformance reports; `k2a` to `k2d` are trial
  runs of the comparison (manifest, scores, isolation records, report, the run's output); `k2d` holds the three-line
  file that was stated as the build and the programs seen in `/proc` during the run; `o1a` is the run with OpenCode,
  with the programs seen and their digests; `arm-start` is the one start of an arm's daemon.
- `records/proto/`: the same runs on the prototype (`p2a` to `p2d`, `p2y` under `CARGO_INCREMENTAL=0`, `q2a` and `q2d`
  on its second step, `o2a` and `o3a` with OpenCode, `r1` and `r2` on its fourth step), the isolation target's records by its own command on both daemons, a directory of records of two
  builds with the report step's refusal, the gate's object of a copy of `p2c` whose manifest was given a kind and a
  clean checkout by hand, and a conformance report of the real build whose `build` was computed by hand ahead of the run.
- `requests/`: the requests as filed.

## The prototype

Four steps, each a commit of its own (`3273c1e747`, `fb3e0dc96e`, `ded25940b0`, `f1cb131676`). The first: an
isolation record states `program` and `bound_versions`; the report step refuses records of two programs and a manifest
whose `contract_version` the records did not bind, prints both names and writes `ran` into the gate's object. The
second: the fixture daemon's round of the isolation step runs the fixture that the manifest states as the run's build,
and the report step refuses a fixture record of another program. The third: the gate's `ran` names each harness by the
name and the version of its file. The fourth: the manifest lists the real build's `eidnara-host` of the isolation cases
where it stands ahead of the run, and the report step refuses a record of another program than the listed one.

No file here is a ticket's change, and the branch opens no pull request.
