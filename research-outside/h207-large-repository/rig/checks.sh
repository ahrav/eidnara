#!/bin/bash
# Seat h207: the repository's local checks (the steps of `bun run check:repo`, one by one) on the prototype's tree,
# on 24 of the host's 96 cores. Each step's exit status is written to checks.log.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h207.6BKA4e
cd /data/tsw/checkout
: > $S/checks.log
step() {
  name=$1; shift
  start=$(date +%s)
  taskset -c 72-95 "$@" > $S/check-$name.log 2>&1
  echo "$name exit=$? seconds=$(( $(date +%s) - start ))" >> $S/checks.log
}
step markers scripts/forbid-comment-markers.sh
step typecheck bun run typecheck
step lint bun run lint
step test-shm-native bun run --cwd packages/shm-native test
step test-fs-observer bun run --cwd packages/fs-observer test
step test-opencode-plugin bun run --cwd packages/opencode-plugin test
step test-pi-plugin bun run --cwd packages/pi-plugin test
step test-cli bun run --cwd packages/cli test
step test-e2e-tests bun run --cwd packages/e2e-tests test
step test-scripts bun test ./scripts
step build bun run build
step tui-compiled git diff --exit-code -- packages/opencode-plugin/src/tui-compiled
echo CHECKS-DONE >> $S/checks.log
