#!/bin/bash
# README Install block, run as written at the tip (ad8268644), with the time of each step.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/tmp/h277.Cm7obu/src || exit 1
step() { local t0=$(date +%s); echo "== $(date -u +%H:%M:%S) START $*"; "$@"; local rc=$?; echo "== $(date -u +%H:%M:%S) END rc=$rc secs=$(( $(date +%s) - t0 )) :: $*"; return $rc; }
step bun install --frozen-lockfile || exit 1
step cargo build --release -p daemon --bin eidnara-host --locked || exit 1
step bun run --cwd packages/shm-native build:native || exit 1
step bun run build || exit 1
step bun run inputs:fetch || exit 1
step bun run payload:release || exit 1
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs) || exit 1
done
echo "== $(date -u +%H:%M:%S) ALL DONE"
ls -la dist-tarballs
