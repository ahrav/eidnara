#!/bin/bash
# The header's five lines on a tree that holds no node_modules, then again behind `bun install`.
S=$1
export PATH=/opt/node/line-24/bin:$PATH
cd $S/fresh
out=$S/runs/fresh; mkdir -p $out; : > $out/summary.txt
run() { local n=$1; shift; local t0=$(date +%s.%N); "$@" > "$out/$n.log" 2>&1; local rc=$?; printf '%s: exit %s in %.1f s :: %s\n' "$n" "$rc" "$(echo "$(date +%s.%N) - $t0" | bc)" "$*" >> $out/summary.txt; }
run a1 cargo +1.98 build -p daemon --bin eidnara-host --locked
run a2 cargo +1.98 build --locked -p portable-conformance --example resumed_task
run a3 bun run --cwd packages/shm-native build
run a4 bun run --cwd packages/opencode-plugin build
run a5 bun run --cwd packages/e2e-tests ensure:pi-dist
run install bun install --frozen-lockfile
run b3 bun run --cwd packages/shm-native build
run b4 bun run --cwd packages/opencode-plugin build
run b5 bun run --cwd packages/e2e-tests ensure:pi-dist
echo done >> $out/summary.txt
