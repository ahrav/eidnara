#!/bin/bash
# README Install steps, tag eidnara-2026.12.27, run as written
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/tmp/h210.VqGLvf/srcA || exit 1
set -x
date -u
bun install --frozen-lockfile || exit 2
date -u
cargo build --release -p daemon --bin eidnara-host --locked || exit 3
date -u
bun run --cwd packages/shm-native build:native || exit 4
date -u
bun run build || exit 5
date -u
bun run inputs:fetch || exit 6
date -u
bun run payload:release || exit 7
date -u
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs) || exit 8
done
date -u
echo BUILD-DONE
