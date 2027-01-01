#!/bin/bash
# the prototype's measurements beside the landed rule, on the build that holds both
S=/data/tsw/tmp/h497.eRKXCT
R="$S/run.sh"; B="$S/wl-proto"
"$R" "$B" debt h497_the_operations_in_turn p3-debt20-run1 H497_N=1000 H497_PERIOD_MS=20
"$R" "$B" debt h497_the_operations_in_turn p3-debt20-run2 H497_N=1000 H497_PERIOD_MS=20
"$R" "$B" landed h497_the_operations_in_turn p3-landed-run3 H497_N=1000
"$R" "$B" none h497_the_operations_in_turn p3-none-run3 H497_N=1000
"$R" "$B" debt h497_the_operations_in_turn p3-debt5-run1 H497_N=1000 H497_PERIOD_MS=5
"$R" "$B" debt h497_the_operations_in_turn p3-debt100-run1 H497_N=1000 H497_PERIOD_MS=100
"$R" "$B" debt h497_a_reader_holds_the_log p3-held-debt-run1 H497_WAIT_S=10 H497_PERIOD_MS=20
"$R" "$B" debt h497_a_second_writer_meanwhile p3-second-debt-run1 H497_N=1000 H497_PERIOD_MS=20
"$R" "$B" landed h497_what_an_operation_leaves p1-leaves-run2 H497_N=1000
echo done > "$S/batch2.done"
