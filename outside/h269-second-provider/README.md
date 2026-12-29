# The second provider of outside seat h269

Outside seat `outside-use-usability` h269 of the campaign eid-1, 29 December 2026. This directory is the seat's
instrument and its evidence; it is no change of the product and lands nowhere.

The bet: write the smallest provider of the portable contract from `docs/portable-contract.md`, the case files and the
conformance crate's pages alone, run every published case file against it, against the pinned build of release 1 and
against a build of the default branch (read at bdfe76a8f0), and write the joint result with its three names.

- `provider.ts`: the provider, a Bun script over one JSON file of records. `provider-try1.ts` is the text of its first
  run (32 pass, 3 fail, 7 not served of the release set).
- `adapter/`: a Rust crate that implements `portable_conformance::Provider` over the script and runs a case directory
  (`second`), the same directory on a build (`build`, `release`) or through the contract crate's client (`through`).
  Its path dependencies name a worktree of the default branch beside it.
- `run.sh`, `variant.sh`, `extra.sh`: one run; one run of both directories under a switch (`SECOND_MUT`); the release
  set with `cautioned` and `derived` listed.
- `probes.txt`, `probes2.txt`: request lines sent by hand. `parity.ts`: the root vectors of
  `crates/portable-gateway/tests/fixtures/root-parity.json` against the provider.
- `probe-cases*/`: three case files of the seat's own. `session.txt`, `session.ts`: one session of 30 lines sent to the
  provider and to a build of bdfe76a8f0 (`runs/session-second.txt`, `runs/session-tip.txt`).
- `runs/`: every report, as `serde_json` writes a `Report`. `table-v1.tsv`, `table-v2.tsv`: one line a case file
  (first run, last run, pinned build, build of bdfe76a8f0).

The findings and the tables stand in the campaign's requests `OUTSIDE-use-*` of this seat.
