# Outside seat h414 (use, usability; O4.4)

The seat's own files. Nothing here is part of the product, and no ticket lands this directory.

The bet: the program road to a joint result under version 2 of the portable contract, as #2574 and #2577 left it, walked
by a host team whose client is a program in a language that is not Rust, with the README, `docs/portable-contract.md`
and the page of `ThroughProgram` in hand. Default branch at `48b3349841`; host x86_64; 31 December, from 06:12 UTC.

## What stands here

- `second/`: a second repository. `Cargo.toml` takes `portable-contract` and `portable-conformance` of this commit by
  path; `src/main.rs` runs one case directory on one provider, at the interface or through a program, and writes the
  report as JSON.
- `second/filter.ts`: the client, in TypeScript under Bun, written from the three published texts. Under
  `H414_END_WITH_GATEWAY` it ends where its gateway has ended; without it, it serves on by the client rule on the end of
  the gateway's output. `H414_FILTER_LOG` names a file for its own record of each line.
- `second/cell.sh`: one run on a real build, in a cell of its own. Its head lists the providers: the pinned build of
  release 1, a debug build of the commit as the daemon crate's lane starts it, a release build with the production
  payload of the README's Install, and each with the client in the gateway's place.
- `second/table.sh`, `second/package.sh`: the cells of the table, thirty and twelve, with `table.tsv` and
  `shared-cases.tsv` behind them. `second/shared.sh`: the lines of the eleven shared-case files.
- `records/walk/`: the runs in the order of the walk, each report with its log, and for a real build the launcher's text
  and digest. `filter.draft-1.ts` is the client as it first ran.
- `records/run-1`, `records/run-2`: the two runs of record of the thirty cells, at the tip's crates.
- `records/prototype-run-1`: the thirty cells on the first prototype.
- `records/package-run-1`, `records/package-run-2`: the twelve cells on the release build. Their reports hold the
  prototype's member `through`, since `second` was built on the prototype by then.
- `records/second-git/`: the README's block for a second repository with the crates of the default branch as a git
  dependency, and what it printed.
- `records/faults-run-1`, `records/faults-run-2`: thirty-three planted faults of the client (`second/faults.list`, made
  and run by `second/faults.sh`), each under the plain and the varied run on both directories; `faults.tsv`, and each
  fault's diff beside its reports. `b12-…package…` are that one fault on the release build.
- `records/tag-run-1`: the walk at the release's tag, with the crate that takes the two crates at
  `contract-release-1` as git dependencies (`second-tag/`).
- `records/varied-check`: the README's varied line compiled against the crates of the tag and of the tip.
- `requests/`: the seat's requests to the lead as filed.

## To make a table again

```bash
cargo build --locked --workspace --all-features --bin eidnara-host --example test_seeder
(cd outside/h414/second && CARGO_TARGET_DIR=../../../target cargo build --offline)
export H414_CELLS=<a private directory, mode 0700, 60 bytes or fewer in its path>
export H414_CONTRACT=<the directory in which the README's first block unpacked the pinned build>
outside/h414/second/table.sh <records dir>
```

and for the release build, from the root of the checkout:

```bash
cargo build --release -p daemon --bin eidnara-host --locked && cargo build --release -p shm-native --locked
bun run inputs:fetch
bun scripts/build-host-payload.ts --release --out "$H414_PACKAGE"
outside/h414/second/package.sh <records dir>
```

## The commits

- `bf85134649`: this directory.
- `dd71b333a8`: a prototype, `Report::through` (a report names what stood between the suite and the build).
- `c74ed9fd69`: a prototype in words, when a client's program in a gateway's place ends.
- `bae6204875`: a prototype in words, the README's block for a program runs the varied form.
- `1a781317d5`: the README's varied line with a reference, the form that the tag's crates take too.

The planted faults, from the root of the checkout: `outside/h414/second/faults.sh <records dir>` (H414_CELLS as above;
about three minutes, and ten more for the one fault whose varied runs are ended at 300 s).
- `2bbbef9df3`, `4f35e0f6f1`: a doc line of the first prototype back on its function, and a prototype: under the
  variation that writes lines for a client to discard, a line that a program hands on under no request id fails as
  the program's.

`records/prototype-run-2` is the thirty cells on `4f35e0f6f1`, and `records/prototype-faults` the two planted faults
whose words that prototype changes.
