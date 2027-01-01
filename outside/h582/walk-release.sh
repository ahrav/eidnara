#!/bin/bash
# Outside seat h582: the road from a checkout of the default branch to the first `written` refer on a release build, as
# it was typed on 1 January 2027, 20:52 to 20:58 UTC. It is a record to read, not a script that was run as one piece.
#
# 1. The README's Install block, less `bun run inputs:fetch` and less the tarballs (README, "Install"):
#      bun install --frozen-lockfile
#      cargo build --release -p daemon --bin eidnara-host --locked
#      bun run --cwd packages/shm-native build:native
#      bun run build
#      bun run payload:release
#    each with /opt/node/line-24/bin first on PATH (Node.js 24.24.0, Bun 1.3.14). The times stand in
#    out/walk-release/install-steps.txt: 2 min 9 s to the end of `bun run build`, 3 s for the payload.
# 2. In the place of `bun run inputs:fetch`, since five of the eight locked inputs name a site that this host does not
#    ask (the lead's road, first walked by the outside seat h457):
#      gh release download eidnara-2026.12.29 --repo ahrav/eidnara -p eidnara-host-linux-x64-gnu-0.1.0.tgz -p SHA256SUMS
#      sha256sum -c --ignore-missing SHA256SUMS            (OK; 377,311,794 bytes)
#      tar -xzf eidnara-host-linux-x64-gnu-0.1.0.tgz -C unpacked
#      each input of release/production-inputs.lock.json copied from unpacked/package/<its payload_path> to
#      target/host-inputs/<its sha256>, and all eight checked with `sha256sum -c` (8 of 8 OK)
# 3. A daemon of that payload, by the pattern of the README's block for the pinned build ("The contract release's pinned
#    build"), with the payload of the checkout in the place of `$contract/build`:
#      build=<checkout>/packages/host-linux-x64-gnu
#      host() { XDG_DATA_HOME="$data" "$build/payload/bin/eidnara-host" "$@"; }
#      digest=$(set -o pipefail; head -c -1 "$build/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
#      host start --payload-dir "$build" --payload-manifest-digest "$digest" < /dev/null
#    The digest so made equals the one that `payload:release` printed (200df4d4...685c).
# 4. `host gateway`, and on its standard input three lines: a Bind of version 2 made from the contract's tables
#    ("versions":[2], "sources":["host_references"], "operations":["find","write"]), the contract's own example of a
#    `refer` (docs/portable-contract.md, "Write's request") with the handle that the Bind answered, and a Find for
#    "harbor". The answers and the gateway's log stand in out/walk-release/walk-answers.txt and walk-log.txt.
# 5. `host stop`.
