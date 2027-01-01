#!/bin/bash
# ten thousand keys, on the build of a3b5d832aa: the debt at 100 ms, the landed rule, and the commit alone
S=/data/tsw/tmp/h497.eRKXCT
R="$S/run.sh"; B="$S/wl-proto7"
"$R" "$B" debt h497_the_operations_in_turn t-debt100-10k-run1 H497_N=10000 H497_PERIOD_MS=100
"$R" "$B" landed h497_the_operations_in_turn t-landed-10k-run1 H497_N=10000
"$R" "$B" none h497_the_operations_in_turn t-none-10k-run1 H497_N=10000
echo done > "$S/batch8.done"
