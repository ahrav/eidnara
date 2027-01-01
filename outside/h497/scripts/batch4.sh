#!/bin/bash
# the prototype in which a request pays a debt that is a period old, beside the landed rule
S=/data/tsw/tmp/h497.eRKXCT
R="$S/run.sh"; B="$S/wl-proto3"
"$R" "$B" debt h497_the_operations_in_turn p3c-debt20-run1 H497_N=1000 H497_PERIOD_MS=20
"$R" "$B" debt h497_the_operations_in_turn p3c-debt20-run2 H497_N=1000 H497_PERIOD_MS=20
"$R" "$B" debt h497_the_operations_in_turn p3c-debt100-run1 H497_N=1000 H497_PERIOD_MS=100
"$R" "$B" debt h497_the_operations_in_turn p3c-debt100-run2 H497_N=1000 H497_PERIOD_MS=100
"$R" "$B" debt h497_the_operations_in_turn p3c-debt5-run1 H497_N=1000 H497_PERIOD_MS=5
"$R" "$B" debt h497_the_operations_in_turn p3c-debt500-run1 H497_N=1000 H497_PERIOD_MS=500
"$R" "$B" landed h497_the_operations_in_turn p3c-landed-run5 H497_N=1000
"$R" "$B" debt h497_a_reader_holds_the_log p3c-held-debt-run1 H497_WAIT_S=10
"$R" "$B" debt h497_a_reader_holds_the_log p3c-held-debt-run2 H497_WAIT_S=10
"$R" "$B" debt h497_a_second_writer_meanwhile p3c-second-debt-run1 H497_N=1000
"$R" "$B" debt h497_a_second_writer_meanwhile p3c-second-debt-run2 H497_N=1000
echo done > "$S/batch4.done"
