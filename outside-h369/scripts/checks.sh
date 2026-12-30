#!/bin/bash
# The repository's local checks that the prototype's four files can touch.
S=$1
export PATH=/opt/node/line-24/bin:$PATH
export TMPDIR=$S/t
cd /data/tsw/checkout
out=$S/logs/checks; mkdir -p $out; : > $out/summary.txt
run() { local n=$1; shift; local t0=$(date +%s); "$@" > "$out/$n.log" 2>&1; echo "$n: exit $? in $(( $(date +%s) - t0 )) s :: $*" >> $out/summary.txt; }
run markers scripts/forbid-comment-markers.sh
run typecheck bun run --cwd packages/e2e-tests typecheck
run lint bun run --cwd packages/e2e-tests lint
run anchors bun scripts/check-doc-anchors.ts HEAD^1
run e2e-unit bun run --cwd packages/e2e-tests test
run root-scripts bun test ./scripts
echo done >> $out/summary.txt
