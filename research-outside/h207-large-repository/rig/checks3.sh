#!/bin/bash
# Seat h207: the checks behind the second commit of the prototype (the child's search), on 24 cores.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h207.6BKA4e
cd /data/tsw/checkout
: > $S/checks3.log
step() {
  name=$1; shift
  start=$(date +%s)
  taskset -c 72-95 "$@" > $S/check3-$name.log 2>&1
  echo "$name exit=$? seconds=$(( $(date +%s) - start ))" >> $S/checks3.log
}
step markers scripts/forbid-comment-markers.sh
step typecheck bun run typecheck
step lint bun run lint
step build bun run build
step tui-compiled git diff --exit-code -- packages/opencode-plugin/src/tui-compiled
step test-pi-plugin bun run --cwd packages/pi-plugin test
step test-opencode-plugin bun run --cwd packages/opencode-plugin test
step test-cli bun run --cwd packages/cli test
step test-e2e-tests bun run --cwd packages/e2e-tests test
echo CHECKS3-DONE >> $S/checks3.log
