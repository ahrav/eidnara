#!/usr/bin/env bash
# rebuild.sh: the release build of the checkout's present source and its payload (seat h466).
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
S=/data/tsw/tmp/h466.Y7dddt
rm -f "$S/rebuild.done"
for step in "cargo build --release -p daemon --bin eidnara-host --locked" "bun run payload:release"; do
  t0=$(date +%s)
  echo "== $step: start $(date -u +%H:%M:%S)"
  if $step > "$S/restep.log" 2>&1; then echo "== ok $(( $(date +%s) - t0 ))s"; else echo "== FAILED rc=$? $(( $(date +%s) - t0 ))s"; tail -30 "$S/restep.log"; echo failed > "$S/rebuild.done"; exit 1; fi
done
echo ok > "$S/rebuild.done"
