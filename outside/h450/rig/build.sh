#!/bin/bash
# README Install block, run in the scratch clone of the tip with the worker's Node of line 24 first on PATH
export PATH=/opt/node/line-24/bin:$PATH
set -x
cd /data/tsw/tmp/h450.uJaZqH/tip || exit 1
date -u
bun install --frozen-lockfile || exit 2
cargo build --release -p daemon --bin eidnara-host --locked || exit 3
bun run --cwd packages/shm-native build:native || exit 4
bun run build || exit 5
bun run inputs:fetch || exit 6
bun run payload:release || exit 7
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs) || exit 8
done
date -u
echo BUILD-DONE
