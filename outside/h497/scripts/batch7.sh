#!/bin/bash
# the final form of the prototype (a debt that stands alone is paid at once), beside the landed rule, on one build
S=/data/tsw/tmp/h497.eRKXCT
R="$S/run.sh"; B="$S/wl-proto6"
"$R" "$B" debt h497_the_operations_in_turn f-debt20-run1 H497_N=1000 H497_PERIOD_MS=20
"$R" "$B" landed h497_the_operations_in_turn f-landed-run1 H497_N=1000
"$R" "$B" debt h497_the_operations_in_turn f-debt100-run1 H497_N=1000 H497_PERIOD_MS=100
"$R" "$B" none h497_the_operations_in_turn f-none-run1 H497_N=1000
"$R" "$B" debt h497_the_operations_in_turn f-debt20-run2 H497_N=1000 H497_PERIOD_MS=20
"$R" "$B" landed h497_the_operations_in_turn f-landed-run2 H497_N=1000
"$R" "$B" debt h497_the_operations_in_turn f-debt100-run2 H497_N=1000 H497_PERIOD_MS=100
"$R" "$B" none h497_the_operations_in_turn f-none-run2 H497_N=1000
"$R" "$B" debt h497_the_operations_in_turn f-debt5-run1 H497_N=1000 H497_PERIOD_MS=5
"$R" "$B" debt h497_the_operations_in_turn f-debt500-run1 H497_N=1000 H497_PERIOD_MS=500
"$R" "$B" landed h497_changes_far_apart f-apart-landed-run1 H497_N=200
"$R" "$B" debt h497_changes_far_apart f-apart-debt20-run1 H497_N=200 H497_PERIOD_MS=20
"$R" "$B" landed h497_changes_far_apart f-apart-landed-run2 H497_N=200
"$R" "$B" debt h497_changes_far_apart f-apart-debt20-run2 H497_N=200 H497_PERIOD_MS=20
"$R" "$B" debt h497_a_reader_holds_the_log f-held-debt-run1 H497_WAIT_S=5 H497_HOLD_S=5
"$R" "$B" debt h497_a_reader_holds_the_log f-held-debt-run2 H497_WAIT_S=5 H497_HOLD_S=5
"$R" "$B" landed h497_a_reader_holds_the_log f-held-landed-run1 H497_WAIT_S=30
"$R" "$B" debt h497_a_second_writer_meanwhile f-second-debt-run1 H497_N=1000
"$R" "$B" landed h497_a_second_writer_meanwhile f-second-landed-run1 H497_N=1000
"$R" "$B" none h497_a_second_writer_meanwhile f-second-none-run1 H497_N=1000
"$R" "$B" debt h497_a_second_writer_meanwhile f-second-debt-run2 H497_N=1000
echo done > "$S/batch7.done"
