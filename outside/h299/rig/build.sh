#!/bin/bash
# Seat h299: the README's Install block, run in the seat's checkout at the default branch's tip. Logs each step's seconds.
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
S=/data/tsw/tmp/h299.VbNU
cd /data/tsw/checkout || exit 9
step() { local t0=$(date +%s); echo "== $(date -u +%T) $*"; "$@"; local rc=$?; echo "== $(date -u +%T) rc=$rc secs=$(( $(date +%s) - t0 )) :: $*"; return $rc; }
git rev-parse HEAD
step bun install --frozen-lockfile || exit 1
step cargo build --release -p daemon --bin eidnara-host --locked || exit 2
step bun run --cwd packages/shm-native build:native || exit 3
step bun run build || exit 4
step bun run inputs:fetch || exit 5
step bun run payload:release || exit 6
rm -rf "$S/tar" && mkdir -p "$S/tar"
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && step npm pack --pack-destination "$S/tar") || exit 7
done
ls -la "$S/tar"
echo "BUILD-DONE $(date -u +%T)"
