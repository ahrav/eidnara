# Seat h391 (use, usability; O3.2): the walk of the named files

Research of an outside seat of the campaign eid-1. It stands on the seat's own branch alone and enters no tree that a
ticket lands. Build under test: the default branch at `74b2e19ffc`, on an x86_64 host.

- `rig/lib.ts` is the rig: a real Pi 1.10.0 in RPC mode with the built plugin, the repository's mock provider with a
  scripted model whose tool calls are given beside the prompt, and either the repository's `direct_host_fixture` or,
  with `H391_INSTALLED=<directory>`, the daemon that an installation made by the README's steps starts itself.
- `rig/*.test.ts` are the walks; each is run from `packages/e2e-tests` as
  `TMPDIR=<a scratch directory> H391_NAME=<name> bun test ../../research/outside-h391/rig/<walk>.test.ts --timeout 1800000`
  with Node 24.24 first on the path, behind `bun install`, `bun run build` and
  `cargo build --locked -p daemon --bin eidnara-host --features direct-host-fixture --example direct_host_fixture`.
  `ways` (the ways of naming), `between` (what stands between two sessions, and the scan), `budget` and `many` (how
  many are recorded and given), `out` (the sight and the ways out), `switches`, `names`, `open`, `twice`, `quick`,
  `cross` (OpenCode), `export`, `smoke` and `keep` (the smallest walk; `keep` leaves the stores for `rig/inspect.ts`).
- `records/<name>/` holds what each run left: the table of the walk as JSON, the turns, the blocks where kept, the
  daemon's log tail. A name that ends in `-run2` is the second run of the same walk; `between-run0` is the walk of the
  changes with the commits at the hour of the run; `installed-*` are the two runs over the installation.
- `requests/` holds the seat's requests to the lead as filed: the bet, seven findings, the result table in two
  parts, the result.
