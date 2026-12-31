#!/usr/bin/env bash
# build.sh: the README's Install block on the checkout's one build tree (seat h466; after seat h389's rig).
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
S=/data/tsw/tmp/h466.Y7dddt
rm -f "$S/build.done"
for step in "bun install --frozen-lockfile" "cargo build --release -p daemon --bin eidnara-host --locked" "bun run --cwd packages/shm-native build:native" "bun run build" "bun run inputs:fetch" "bun run payload:release"; do
  t0=$(date +%s)
  echo "== $step: start $(date -u +%H:%M:%S)"
  if $step > "$S/step.log" 2>&1; then echo "== ok $(( $(date +%s) - t0 ))s"; else echo "== FAILED rc=$? $(( $(date +%s) - t0 ))s"; tail -30 "$S/step.log"; echo failed > "$S/build.done"; exit 1; fi
done
echo ok > "$S/build.done"
