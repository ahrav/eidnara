# The evidence of the outside seat h228 (explore, fields)

This directory is no part of the product and lands nowhere. It keeps what the seat measured with, on its own branch
`eid-outside/eid-1/outside-h228-fields`, because a seat's host is ended with its files. The findings and the table
stand in the campaign's requests (`OUTSIDE-explore-*.md`).

The bet: names that look equal. What a release build of the default branch's tip (`0ecf6da83`) does with two names
that a person or a host would call the same and whose bytes differ, or the other way round: workspace ids,
principals, host sessions, project directories, aliases and keys, laid in pairs through each surface that takes the
name (Bind under versions 1 and 2, `reach`, the tool mode's launch, the seeding statement, a plugin's route, the
plugins' own reading of a name, `workspace erase-record` and `workspace delete-memory`).

## What is here

- `mkpayload.ts`: stages a production payload around an already built release `eidnara-host`, as
  `scripts/build-contract-release.ts` stages one, without the archive and without zigbuild. `host.sh`: runs that
  binary under one organization's data root, configuration directory and home (`a` and `b` the tip's build, `c` the
  prototype's). `lib.sh`: a gateway as a coprocess, the request lines, the seeding statement, the tool mode's call.
- `mw.sh` (workspace ids), `mp.sh` and `mpc.sh` (principals, on the tip's and on the prototype's build), `md.sh`
  (directories): one pair a call; each prints one row a cell, the pair, the kind, the surface, the cell and its
  detail, with a tab between.
- `../crates/daemon/tests/outside_h228_names.rs`: the probe of a plugin's route (harness `opencode` and `pi`)
  against a daemon that already runs under `H228_DATA_ROOT`; `runs/pairs-*.tsv` are its inputs, the names in
  hexadecimal.
- `root.ts`, `rootpairs.ts`, `principal.ts`, `lifecycle-root.ts`: the plugins' own `resolveProjectRootDirectory`,
  `loadPluginConfig` and `resolveLifecycleDataRoot` under Bun, for a working directory, for pairs of directories, for
  user files and for spellings of the data root.
- `h228-undecodable-directory-pi.test.ts` with `in-directory.mjs`, and
  `h228-undecodable-directory-opencode.test.ts`: the end-to-end drivers on the tree's own stack
  (`packages/e2e-tests`), with Pi's CLI started inside a directory whose name only `printf` can write.
- `runs/`: the rows. `rows-workspace.tsv` (120), `rows-principal.tsv` (80), `rows-directory.tsv` (126),
  `rows-route-root.tsv` (101), `rows-route-ps.tsv` (86), `rows-session-alias.tsv` (45), `rows-plugin-root.tsv` (15)
  and `rows-route-reserved.tsv` (6, a route at an unmapped workspace's reserved spelling) of the tip; `rows-principal-proto.tsv` (63), `rows-principal-loader-proto.txt` and `rows-route-after.tsv` (12) of the
  prototypes; `e2e-lines.txt`, the end-to-end drivers' lines with the plugins of the tip and of the branch head;
  `data-root-spellings.txt`, one data root under eight spellings at `eidnara-host status` (the tip's build and the
  third prototype's) and at the plugins' lifecycle; `empty-data-home.txt`, `XDG_DATA_HOME` unset, empty and relative
  at `eidnara daemon status` and at `eidnara-host status` and `stop`.

The scripts name the seat's scratch directory (`/data/tsw/tmp/h228.Oz1fgm`) where they ran; to repeat a run, put
another directory in its place, 84 bytes or fewer with `/a/data` behind it.

## The prototypes on this branch

1. `packages/opencode-plugin/src/features/context/project-identity.ts`: a working directory whose bytes are not
   the UTF-8 of the runtime's string gets a root of its own; the test beside it lays two such directories and fails
   at the commit before.
2. `host_runtime::check_principal`, the gateway's `Identity::named`, the plugins' `PrincipalSchema`, the wire
   document's row and two sentences of the contract and the README: a principal has one form (NFC, no control
   character, no U+FFFD, no white space at either end).
3. `default_data_root` in `crates/host-runtime/src/instance.rs` and `instance_failure` in `eidnara-host`: an
   `XDG_DATA_HOME` with a `..` component is refused where the environment is read, as `unavailable` with
   `data_dir_insecure` and a line that names the cause, in place of `wedged`; one pinned row of
   `crates/daemon/tests/lifecycle_cli.rs` changes with it.

## To repeat a run

```bash
cargo build --release --locked -p daemon --bin eidnara-host
bun outside-h228/mkpayload.ts "$PWD" target/release/eidnara-host "$S/bld/build"      # prints the manifest's digest
mkdir -p "$S/a/home" "$S/a/config" && mkdir -m 700 "$S/a/data"
outside-h228/host.sh a start --payload-dir "$S/bld/build" --payload-manifest-digest <digest> < /dev/null
touch "$S/a/data/eidnara/portable-seeding.marker"
outside-h228/mw.sh NORM "$(printf 'caf\xc3\xa9-n')" "$(printf 'cafe\xcc\x81-n')"
cargo test --locked -p daemon --test outside_h228_names --no-run
H228_DATA_ROOT="$S/a/data" H228_PAIRS=outside-h228/runs/pairs-root.tsv H228_OUT=rows.tsv \
  target/debug/deps/outside_h228_names-<hash> --nocapture
outside-h228/host.sh a stop
```

The end-to-end drivers run from `packages/e2e-tests` with the plugins built (`bun run --cwd packages/shm-native
build`, the two plugins' `build`) and Node.js 24 first on `PATH`:

```bash
cd packages/e2e-tests && cp ../../outside-h228/h228-undecodable-directory-pi.test.ts tests/
H228_E2E_CASE=twin H228_E2E_OUT=/path/e2e.txt bun test tests/h228-undecodable-directory-pi.test.ts --timeout 900000
rm tests/h228-undecodable-directory-pi.test.ts
```
