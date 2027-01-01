# Records of the outside seat h520 (explore, fields; the source's statement O2.2)

Seat h520 of the campaign eid-1, from 07:06 UTC on 1 January 2027, host x86_64, kernel
6.12.120-145.220.amzn2023. This directory holds the seat's records and is no part of the product: no ticket
lands it. The prototype is five commits of this branch, on the default branch's `e6ab7712a2`:

- `121ac44b3f`: a connection key that can be narrowed, the key overwritten once used, and a closed memory image.
- `7785d6ea4e`: a caveat can pin the module of a route.
- `73240e48fd`: the closed image is a serving gateway's own choice (it failed 19 of the tree's tests on the two
  commits before).
- `fe9b400043`: a test of the control path for `host.shutdown` and `host.projects` on a narrowed connection.
- `d38cbd8659`: a test over the fixture daemon for a gateway that narrows its key (committed and pushed by the
  campaign's clock at 09:23 UTC under its own message, "Keep the work of the outside seat h520 as it stood at its end").

The bet: the daemon's key itself (`eidnara/run/connection.json`, the one secret of the setup handshake), read as a
cloud's request signing, a capability system and a kernel hold a root secret.

## What stands where

- `requests/`: the seat's requests to the lead as filed, with the lead's answers. `OUTSIDE-explore-bet` is the bet;
  `OUTSIDE-explore-key-roads`, `-narrowed-key`, `-keyless-gateway` and `-closed-image` are the findings; `-ideas` is what remains; `-table` and
  `-table-2` the result table; `-result` the result note.
- `wire-draft.md`: a draft of what a ticket would add to `docs/host-wire-protocol.md` for the narrowed key. The
  prototype changes no document.
- `scripts/`: what made each row.
  - `census.sh <label> <payload dir> <data root> <home> <cfg> <yes|no>`: every cell of the tables 1 and 2 for one
    build, on a daemon that the script starts and ends. It was written for the first two commits, whose image is closed
    unless `EIDNARA_KEEP_IMAGE_OPEN` is set; on the last two the image is open unless a gateway's launch sets
    `EIDNARA_CLOSE_IMAGE=1`.
  - `keyless.sh`: the gateway that never holds the daemon's key (a view with a narrowed publication, inside a
    Landlock domain), the five Binds and the three targets. `records.sh`: the same gateway over a store with records.
  - `keepout.rs`: the launcher of the domain, 74 lines, `rustc --edition 2021 -O keepout.rs`.
  - `long-gw.sh`: one gateway of the tip for 90 seconds and 60 Finds, its image scanned four times.
  - `run-tests.sh`: the tree's tests that the prototype can affect. `ab-open-image.sh`: the 19 tests that the closed
    image fails, with the image left open.
  - `build-tip-rel.sh`: the tip's release build in the seat's one build tree.
  - `run-gw.sh`, `run-gw-reach.sh`: the first hour's runs on the debug builds.
- `logs/`: what each run printed. `census-tip-release.log`; `census-prototype-release.log` (on `121ac44b3f`) and
  `census-prototype-release-2.log` (on `7785d6ea4e`); `keyless.log`, `keyless-2.log`, `domain-tip-gateway.txt`,
  `records.log`; `timing-release.txt`, `timing-debug.txt`; `compat.txt`; `long-gw.log`; `tests-branch.log`
  (`121ac44b3f`), `tests-branch-2.log` and `tests-portable-others.log` (`7785d6ea4e`), `tests-ab-open-image.log`,
  `tests-branch-3.log` (`73240e48fd`); `final-gateway-cells.txt`; and the first hour's files. A handle in a
  gateway's answer is written `<handle>`. No file holds a byte of a key.

The probe is `crates/host-runtime/examples/scope_probe.rs` (`cargo build --release --locked -p host-runtime --example
scope_probe`): `names`, `mint`, `memscan`, `connects`, `targets`.

## How a row is made again

1. The inputs, by the release's road and not by `bun run inputs:fetch`: `gh release download eidnara-2026.12.29
   --repo ahrav/eidnara` with the patterns `eidnara-host-linux-x64-gnu-0.1.0.tgz` and `SHA256SUMS`, the sum checked,
   the tarball's `payload/` copied to `target/host-inputs/<sha256>` by the sums of
   `release/production-inputs.lock.json`, `sha256sum -c`: 8 of 8.
2. A build: `cargo build --release --locked -p daemon --bin eidnara-host`, then `bun scripts/build-host-payload.ts
   --release --out <dir> --addon <the tarball's payload/native/shm_native.node>`, with `/opt/node/line-24/bin` first
   on the path. The digest that `start` takes is the SHA-256 of `payload-manifest.json` without its last newline.
3. `census.sh` for the tip's payload with `no` and for the branch's with `yes`; `keyless.sh` and `records.sh` with the
   branch's daemon running under `p2` and the tip's under `t2`.

The scripts name the seat's scratch directory through `~/research/outside/scratch-path.txt`; a reader who runs them
writes the path of a directory of their own there, with `proj/a`, `proj/b`, `proj/c`, `cred/` (mode 700) and `logs/`
in it.

## What the records leave unestablished

One run of each cell on each build, on one idle host with one user. No core file, no second user, no signal from
inside a domain, no harness with a plugin, no model child, no macOS; the daemon's 136 test files whose name does not
begin `portable`, the other crates and the TypeScript packages were not run.
