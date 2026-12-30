#!/bin/bash
# Checks out a commit, builds by the header's lines as that commit's header has them, runs the walk once.
# $1 scratch, $2 commit, $3 run name
S=$1; C=$2; N=$3
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 9
git checkout -q --detach "$C" || exit 9
mkdir -p "$S/runs/$N"
git rev-parse HEAD > "$S/runs/$N/commit"
{
  cargo +1.98 build -p daemon --bin eidnara-host --locked 2>&1 | tail -2
  if [ -f crates/portable-conformance/examples/resumed_task.rs ]; then
    cargo +1.98 build --locked -p portable-conformance --example resumed_task 2>&1 | tail -2
  fi
  bun run --cwd packages/shm-native build 2>&1 | tail -1
  bun run --cwd packages/opencode-plugin build 2>&1 | tail -1
  bun run --cwd packages/e2e-tests ensure:pi-dist 2>&1 | tail -1
} > "$S/runs/$N/build.log" 2>&1
"$S/walk.sh" "$S" "$N"
