#!/bin/bash
# The header's build lines 2 to 5 of packages/e2e-tests/scripts/typed-walk.ts, each timed.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout
S=$1
run() {
  local n=$1; shift
  local t0=$(date +%s.%N)
  "$@" > "$S/logs/build$n.log" 2>&1
  local rc=$?
  local t1=$(date +%s.%N)
  echo "line $n: exit=$rc seconds=$(echo "$t1 - $t0" | bc) :: $*" >> "$S/logs/build-times.txt"
}
run 2 cargo +1.98 build --locked -p portable-conformance --example resumed_task
run 3 bun run --cwd packages/shm-native build
run 4 bun run --cwd packages/opencode-plugin build
run 5 bun run --cwd packages/e2e-tests ensure:pi-dist
echo done > "$S/logs/build-rest.done"
