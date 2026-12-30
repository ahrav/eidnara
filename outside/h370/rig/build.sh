#!/usr/bin/env bash
# The README's Install block (seat h370): one build tree, the checkout's own.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
S=$1
for step in "bun install --frozen-lockfile" "cargo build --release -p daemon --bin eidnara-host --locked" "bun run --cwd packages/shm-native build:native" "bun run build" "bun run inputs:fetch" "bun run payload:release"; do
  t0=$(date +%s)
  echo "== $step: start $(date -u +%H:%M:%S)"
  if $step > "$S/step.log" 2>&1; then echo "== ok $(( $(date +%s) - t0 ))s"; else echo "== FAILED rc=$? $(( $(date +%s) - t0 ))s"; tail -30 "$S/step.log"; echo failed > "$S/build.done"; exit 1; fi
done
echo ok > "$S/build.done"
