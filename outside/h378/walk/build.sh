#!/bin/bash
# README Install steps, at the tip, run as written (form borrowed from seat h351's walk/build.sh).
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 9
step() { echo "=== $(date -u +%H:%M:%S) $*"; }
step "bun install"; bun install --frozen-lockfile || exit 1
step "cargo build"; cargo build --release -p daemon --bin eidnara-host --locked || exit 2
step "shm-native"; bun run --cwd packages/shm-native build:native || exit 3
step "bun run build"; bun run build || exit 4
step "inputs:fetch"; bun run inputs:fetch || exit 5
step "payload:release"; bun run payload:release || exit 6
step "pack"; mkdir -p /data/tsw/tmp/h378.Y28aEd/dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination /data/tsw/tmp/h378.Y28aEd/dist-tarballs) || exit 7
done
step "done"; echo BUILD_OK
