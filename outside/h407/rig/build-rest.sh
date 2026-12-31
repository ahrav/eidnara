#!/usr/bin/env bash
# build-rest.sh: the README's Install block behind its cargo step, on the checkout's one build tree (seat h407).
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
S=$(cat ~/research/outside/scratch-path.txt)
tail --pid="$(cat $S/build.pid)" -f /dev/null
for step in "bun install --frozen-lockfile" "bun run --cwd packages/shm-native build:native" "bun run build" "bun run inputs:fetch" "bun run payload:release"; do
  t0=$(date +%s)
  echo "== $step: start $(date -u +%H:%M:%S)"
  if $step > "$S/step.log" 2>&1; then echo "== ok $(( $(date +%s) - t0 ))s"; else echo "== FAILED rc=$? $(( $(date +%s) - t0 ))s"; tail -30 "$S/step.log"; echo failed > "$S/build.done"; exit 1; fi
done
echo ok > "$S/build.done"
