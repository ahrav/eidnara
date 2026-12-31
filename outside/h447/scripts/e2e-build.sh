#!/bin/bash
# The builds that the header of packages/e2e-tests/scripts/typed-walk.ts names, timed (seat h447).
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
run() { local s=$(date +%s); "$@" > "/data/tsw/tmp/h447.HNCTOo/e2e-step.log" 2>&1; local e=$?; echo "exit=$e seconds=$(( $(date +%s) - s )) :: $*"; if [ $e -ne 0 ]; then tail -20 /data/tsw/tmp/h447.HNCTOo/e2e-step.log; fi; }
run bun install --frozen-lockfile
run cargo build -p daemon --bin eidnara-host --locked
run cargo build --locked -p portable-conformance --example resumed_task
run bun run --cwd packages/shm-native build
run bun run --cwd packages/opencode-plugin build
run bun run --cwd packages/e2e-tests ensure:pi-dist
echo done
