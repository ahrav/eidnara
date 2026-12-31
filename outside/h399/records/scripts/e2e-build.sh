#!/bin/bash
# The builds that the header of packages/e2e-tests/scripts/typed-walk.ts names, timed.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
run() { local s=$(date +%s.%N); "$@" > /dev/null 2>&1; local e=$?; echo "exit=$e seconds=$(echo "$(date +%s.%N) - $s" | bc) :: $*"; }
run cargo build -p daemon --bin eidnara-host --locked
run cargo build --locked -p portable-conformance --example resumed_task
run bun run --cwd packages/shm-native build
run bun run --cwd packages/opencode-plugin build
run bun run --cwd packages/e2e-tests ensure:pi-dist
echo done
