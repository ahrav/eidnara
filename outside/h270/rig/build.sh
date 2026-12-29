#!/bin/bash
# Seat h270: the README's Install block, run in the scratch clone of the tip. Logs each step's seconds.
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
S=/data/tsw/tmp/h270.MAVagl
cd "$S/src" || exit 9
step() { local t0=$(date +%s); echo "== $(date -u +%T) $*"; "$@"; local rc=$?; echo "== $(date -u +%T) rc=$rc secs=$(( $(date +%s) - t0 )) :: $*"; return $rc; }
step bun install --frozen-lockfile || exit 1
step cargo build --release -p daemon --bin eidnara-host --locked || exit 2
step bun run --cwd packages/shm-native build:native || exit 3
step bun run build || exit 4
step bun run inputs:fetch || exit 5
step bun run payload:release || exit 6
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && step npm pack --pack-destination ../../dist-tarballs) || exit 7
done
ls -la dist-tarballs
echo "BUILD-DONE $(date -u +%T)"
