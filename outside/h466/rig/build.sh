#!/usr/bin/env bash
# build.sh: the README's Install block on the checkout's one build tree (seat h466; after seat h389's rig), but for one
# step: the eight locked inputs come from the repository's own release on GitHub (rig/inputs-by-release.sh), by the
# driver's road of 19:45 UTC on 31 December, and not by `bun run inputs:fetch`, which asks huggingface.co for five of
# them. The seat's own build of 18:06 UTC ran `inputs:fetch`, once, before that ruling.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
S=/data/tsw/tmp/h466.Y7dddt
rm -f "$S/build.done"
for step in "bun install --frozen-lockfile" "cargo build --release -p daemon --bin eidnara-host --locked" "bun run --cwd packages/shm-native build:native" "bun run build" "$S/rig/inputs-by-release.sh" "bun run payload:release"; do
  t0=$(date +%s)
  echo "== $step: start $(date -u +%H:%M:%S)"
  if $step > "$S/step.log" 2>&1; then echo "== ok $(( $(date +%s) - t0 ))s"; else echo "== FAILED rc=$? $(( $(date +%s) - t0 ))s"; tail -30 "$S/step.log"; echo failed > "$S/build.done"; exit 1; fi
done
echo ok > "$S/build.done"
