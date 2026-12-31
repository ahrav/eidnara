#!/usr/bin/env bash
# Outside seat h483: the TypeScript rows left behind the first script, once each with the time limit of `test:rust`.
S=$(cat ~/research/outside/scratch-path.txt)
R=~/research/outside/run-row.sh
export XDG_CACHE_HOME=$S/cache ROW_CWD=/data/tsw/checkout/packages/e2e-tests TMPDIR=$S/t
row() { timeout 1500 $R "$1" bun test --timeout 600000 "tests/$2.test.ts" -t "$3"; }
row t28 compare-scripted "stops a turn at its deadline, records it as censored and keeps it in the latency count"
row t39 compare-scripted "answers and calls the model with memory turned off as the harness alone does"
row t45 standing-rules-older-store "stands in the first request behind the update, and nobody said it again"
echo ROWS_TS2_DONE
