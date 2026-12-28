#!/bin/bash
# one run of seat h182's driver: run.sh <tip|pb> <pi|opencode> <label> [only]
. /data/tsw/tmp/h182.vuqc/env.sh
S=/data/tsw/tmp/h182.vuqc
build=$1; harness=$2; label=$3
export H182_BUILD=$build H182_HARNESS=$harness H182_OUT=/home/tsw/research/outside/runs/$label H182_ROOT=$S/t/$label H182_ONLY=$4
mkdir -p "$H182_OUT" "$H182_ROOT"
cd $S/$build/packages/e2e-tests && bun test tests/h182-two-people.test.ts --timeout 3000000 > "$H182_OUT/bun-test.log" 2>&1
echo "exit $?" >> "$H182_OUT/bun-test.log"
