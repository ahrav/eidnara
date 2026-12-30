#!/bin/bash
S=$1
"$S/at-commit.sh" "$S" 774783bad^1 before-2308
"$S/at-commit.sh" "$S" 774783bad after-2308
# back to the tip, with its build
cd /data/tsw/checkout && git checkout -q --detach e39478d2b
export PATH=/opt/node/line-24/bin:$PATH
{
  cargo +1.98 build -p daemon --bin eidnara-host --locked 2>&1 | tail -2
  cargo +1.98 build --locked -p portable-conformance --example resumed_task 2>&1 | tail -2
  bun run --cwd packages/shm-native build 2>&1 | tail -1
  bun run --cwd packages/opencode-plugin build 2>&1 | tail -1
  bun run --cwd packages/e2e-tests ensure:pi-dist 2>&1 | tail -1
} > "$S/logs/back-to-tip.log" 2>&1
echo done > "$S/logs/bisect.done"
