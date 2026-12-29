#!/bin/bash
# Seat h293: the README's Install block in the seat's one checkout (one build tree). bash build.sh <tarball dir>
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin:$HOME/.cargo/bin
S=/data/tsw/tmp/h293.fyB2Cg
out=$1
cd /data/tsw/checkout || exit 7
git rev-parse HEAD
date -u +%T
bun install --frozen-lockfile || exit 11
date -u +%T
cargo build --release -p daemon --bin eidnara-host --locked || exit 12
date -u +%T
bun run --cwd packages/shm-native build:native || exit 13
date -u +%T
bun run build || exit 14
date -u +%T
bun run inputs:fetch || exit 15
date -u +%T
bun run payload:release || exit 16
date -u +%T
mkdir -p $out
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination $out) || exit 17
done
date -u +%T
echo BUILD-DONE
