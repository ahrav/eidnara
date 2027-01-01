#!/bin/bash
# the prototype with a short wait for a reader, beside the landed rule, on the build that holds both
S=/data/tsw/tmp/h497.eRKXCT
R="$S/run.sh"; B="$S/wl-proto2"
"$R" "$B" debt h497_the_operations_in_turn p3b-debt20w25-run1 H497_N=1000 H497_PERIOD_MS=20 H497_READER_WAIT_MS=25
"$R" "$B" debt h497_the_operations_in_turn p3b-debt20w25-run2 H497_N=1000 H497_PERIOD_MS=20 H497_READER_WAIT_MS=25
"$R" "$B" debt h497_the_operations_in_turn p3b-debt20w0-run1 H497_N=1000 H497_PERIOD_MS=20 H497_READER_WAIT_MS=0
"$R" "$B" debt h497_the_operations_in_turn p3b-debt5w25-run1 H497_N=1000 H497_PERIOD_MS=5 H497_READER_WAIT_MS=25
"$R" "$B" debt h497_the_operations_in_turn p3b-debt100w25-run1 H497_N=1000 H497_PERIOD_MS=100 H497_READER_WAIT_MS=25
"$R" "$B" landed h497_the_operations_in_turn p3b-landed-run4 H497_N=1000
"$R" "$B" debt h497_a_reader_holds_the_log p3b-held-debt-run1 H497_WAIT_S=10
"$R" "$B" debt h497_a_reader_holds_the_log p3b-held-debt-run2 H497_WAIT_S=10
"$R" "$B" landed h497_a_reader_holds_the_log p3b-held-landed-run2 H497_WAIT_S=30
"$R" "$B" debt h497_a_second_writer_meanwhile p3b-second-debt-run1 H497_N=1000
"$R" "$B" landed h497_a_second_writer_meanwhile p3b-second-landed-run2 H497_N=1000
"$R" "$B" none h497_a_second_writer_meanwhile p3b-second-none-run2 H497_N=1000
echo done > "$S/batch3.done"
