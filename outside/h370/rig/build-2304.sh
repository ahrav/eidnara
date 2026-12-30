#!/usr/bin/env bash
# The README's Install block at the head of the open branch eid/eid-1/2304-workspace-import (960b51ea0), for a replay
# of the seat's findings alone (seat h370). One build tree: the worktree's target is a link to the checkout's.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h370.YO45xI
cd $S/wt2304 || exit 1
for step in "bun install --frozen-lockfile" "cargo build --release -p daemon --bin eidnara-host --locked" "bun run --cwd packages/shm-native build:native" "bun run build" "bun run inputs:fetch" "bun run payload:release"; do
  t0=$(date +%s)
  echo "== $step: start $(date -u +%H:%M:%S)"
  if $step > "$S/step-2304.log" 2>&1; then echo "== ok $(( $(date +%s) - t0 ))s"; else echo "== FAILED rc=$? $(( $(date +%s) - t0 ))s"; tail -30 "$S/step-2304.log"; echo failed > "$S/build-2304.done"; exit 1; fi
done
echo ok > "$S/build-2304.done"
