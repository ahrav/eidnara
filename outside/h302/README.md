# Outside seat h302 (explore, system): every pair of releases

The bet: every ordered pair of nine builds (the eight tags `contract-release-1`, `eidnara-2026.12.27`, `.27.2`,
`.28`, `.28.2`, `.28.3`, `.28.4`, `.29` and the default branch at `a611e993f0d3`), with parts of two ages at each
joint. Run on 30 December 2026 on one host (x86_64, 96 cores), debug builds, one run a pair. The findings and the
result table are the requests under `requests/`; this directory holds what ran and what it left.

Nothing here is part of a package, a gate or a lane. The scripts name the seat's scratch directory in their second
line (`S=`); set it to a directory of your own.

## What is here

- `harness/versions.txt`: the nine builds by name, tag and commit.
- `harness/build-all.sh`: one build tree, each build in turn: `eidnara-host`, the example `grid` of that build's
  `portable-conformance`, and the case files, kept by name. `build-refclient.sh` adds each build's reference client,
  `build-tolerant.sh` the example with the switch of `tolerant-r4.patch` to `tolerant-r7.patch`.
- `harness/grid.rs`: the example, 40 lines: one case directory through the release's own `BuildProvider` against the
  launcher of any build. At the tip it stands in the tree as `crates/portable-conformance/examples/outside_h302_grid.rs`
  and takes the word `as-a-client`, which calls the prototype `BuildProvider::read_as_a_client()`.
- The joints, one script a pair (`A B`), over `harness/pairs.txt`:
  `g-pair.sh` (A's case files against B's build), `gt-pair.sh` (the same, read as a client reads),
  `r-pair.sh` (A's reference client at B's gateway), `c-pair.sh` with `h302-c-pi.ts` (a typed sentence from A's Pi plugin to
  the capture queue of B's direct-host fixture, built by `build-fixture.sh`), `p-pair.sh` with `h302-p-pi.ts` and `h302-p-oc.ts` (A's Pi and
  OpenCode plugin in a scripted session at B's daemon), `p2-pair.sh` with `h302-p2-pi.ts` (the memory and note tools),
  `l-pair.sh` (A's lifecycle commands at B's running daemon), `s-pair.sh` and `s2-pair.sh` with `probe.ts` (a data root
  from A to B and back, read by Find and Read; erase and delete), `u-pair.sh` with `h302-u-pi.ts` (an update and the way
  back through Pi), `d-pair.sh` (one named seeding statement sent by A and again by B), `f-pair.sh` with `h302-f-pi.ts` (a
  session of 16 turns folded by B's fixture and applied by A's Pi plugin), `cf-pair.sh` with `h302-cf-oc.ts` (the typed sentence
  and the folded session through OpenCode). The three `*-sum.sh` print one line a pair.
- The TypeScript files of joints P, P2 and U run from `packages/e2e-tests` of the tree of the release whose plugin they
  drive, with Bun 1.3.14 and Node 24 first on `PATH`, after `bun install --frozen-lockfile --ignore-scripts`,
  `bun run build` and a release build of `shm-native` copied to `packages/shm-native/shm_native.node`.
- `apply-direction.sh` with `earlier-wire-words-as-of-r7.json`: the direction prototype of the branch (commit `a77583f3d`), applied to
  the tree of `eidnara-2026.12.28.4` so that its plugin could be run with the list of words it would have carried.
- Instruments, which are no proposals: `fence-off-instrument.patch` (the plugin's check of the wire word switched off,
  one line), `plant-later-member-tip.patch` and `plant-later-member-any-version-tip.patch` (a tip gateway that adds one
  member to a bound answer), `tolerant-r*.patch` (the provider's check of an answer line under an environment switch).
- `results/`: the one-line summaries of each joint, `records.tar.gz`, the records of every run (the suite's reports,
  the sessions' records, the walks), and `records-second-run.tar.gz`, the second run of every joint but the two probes in
  OpenCode, whose
  summaries equal the first run's line for line.
- `requests/`: the seat's requests as filed.

## Prototypes on this branch, in the product's tree

- `crates/portable-conformance/src/build_provider.rs`: `BuildProvider::read_as_a_client()` and `ahead()`, with the example
  `outside_h302_grid` and one test in `crates/daemon/tests/portable_build.rs` (finding `suite-reads-strictly`).
- `packages/opencode-plugin/src/shared`: the state `unavailable:daemon_of_another_build` for a memory call behind a named
  daemon of another build, with one test (finding `tools-misstate-another-build`).
- `release/earlier-wire-words.json`, `daemonAge` and a second notice, handed through both plugins (finding
  `refusal-knows-no-direction`), with two tests.
