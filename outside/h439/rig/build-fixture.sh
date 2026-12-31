#!/bin/bash
# build-fixture.sh: what the repository's scripted-harness road (packages/e2e-tests/scripts/typed-walk.ts) asks to be
# built first, on the checkout's one build tree (seat h439).
export PATH=/opt/node/line-24/bin:$PATH
S=$(cat ~/research/outside/scratch-path.txt)
cd /data/tsw/checkout || exit 1
for step in "cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked" "cargo build -p daemon --bin eidnara-host --locked" "bun run --cwd packages/e2e-tests ensure:pi-dist"; do
  t0=$(date +%s)
  echo "== $step: start $(date -u +%H:%M:%S)"
  if $step > "$S/step2.log" 2>&1; then echo "== ok $(( $(date +%s) - t0 ))s"; else echo "== FAILED rc=$? $(( $(date +%s) - t0 ))s"; tail -30 "$S/step2.log"; echo failed > "$S/build2.done"; exit 1; fi
done
echo ok > "$S/build2.done"
