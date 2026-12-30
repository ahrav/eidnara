#!/bin/bash
# The README's Install block behind the cargo build, with the time of each step (seat h374, after seat h352's).
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
step() { local t0=$(date +%s); echo "== $(date -u +%H:%M:%S) START $*"; "$@"; local rc=$?; echo "== $(date -u +%H:%M:%S) END rc=$rc secs=$(( $(date +%s) - t0 )) :: $*"; return $rc; }
step bun install --frozen-lockfile || exit 1
step bun run --cwd packages/shm-native build:native || exit 1
step bun run build || exit 1
step bun run inputs:fetch || exit 1
step bun run payload:release || exit 1
echo "== $(date -u +%H:%M:%S) ALL DONE"
