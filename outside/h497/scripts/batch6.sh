#!/bin/bash
# the table of record, on the build of deb821b1b0: the landed rule, the commit alone, and the debt at four periods
S=/data/tsw/tmp/h497.eRKXCT
R="$S/run.sh"; B="$S/wl-proto5"
"$R" "$B" landed h497_the_operations_in_turn r-landed-run1 H497_N=1000
"$R" "$B" debt h497_the_operations_in_turn r-debt20-run1 H497_N=1000 H497_PERIOD_MS=20
"$R" "$B" debt h497_the_operations_in_turn r-debt100-run1 H497_N=1000 H497_PERIOD_MS=100
"$R" "$B" none h497_the_operations_in_turn r-none-run1 H497_N=1000
"$R" "$B" landed h497_the_operations_in_turn r-landed-run2 H497_N=1000
"$R" "$B" debt h497_the_operations_in_turn r-debt20-run2 H497_N=1000 H497_PERIOD_MS=20
"$R" "$B" debt h497_the_operations_in_turn r-debt100-run2 H497_N=1000 H497_PERIOD_MS=100
"$R" "$B" none h497_the_operations_in_turn r-none-run2 H497_N=1000
"$R" "$B" debt h497_the_operations_in_turn r-debt5-run1 H497_N=1000 H497_PERIOD_MS=5
"$R" "$B" debt h497_the_operations_in_turn r-debt500-run1 H497_N=1000 H497_PERIOD_MS=500
"$R" "$B" debt h497_the_operations_in_turn r-debt20w0-run1 H497_N=1000 H497_PERIOD_MS=20 H497_READER_WAIT_MS=0
"$R" "$B" landed h497_a_second_writer_meanwhile r-second-landed-run1 H497_N=1000
"$R" "$B" debt h497_a_second_writer_meanwhile r-second-debt-run1 H497_N=1000
"$R" "$B" none h497_a_second_writer_meanwhile r-second-none-run1 H497_N=1000
"$R" "$B" landed h497_a_second_writer_meanwhile r-second-landed-run2 H497_N=1000
"$R" "$B" debt h497_a_second_writer_meanwhile r-second-debt-run2 H497_N=1000
"$R" "$B" none h497_a_second_writer_meanwhile r-second-none-run2 H497_N=1000
echo done > "$S/batch6.done"
