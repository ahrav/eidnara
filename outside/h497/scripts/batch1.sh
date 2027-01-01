#!/bin/bash
# the landed measurements of parts 1 and 2, one behind the other
S=/data/tsw/tmp/h497.eRKXCT
R="$S/run.sh"; B="$S/wl-landed"
"$R" "$B" landed h497_what_an_operation_leaves p1-leaves-run1 H497_N=1000
"$R" "$B" none h497_a_keys_history p1-history-none-run1 H497_CHAIN=10000
"$R" "$B" landed h497_other_writes_ahead_in_the_log p1-ahead-landed-run1
"$R" "$B" none h497_other_writes_ahead_in_the_log p1-ahead-none-run1
"$R" "$B" landed h497_a_second_writer_meanwhile p1-second-landed-run1 H497_N=1000
"$R" "$B" none h497_a_second_writer_meanwhile p1-second-none-run1 H497_N=1000
"$R" "$B" landed h497_a_reader_holds_the_log p2-held-landed-run1 H497_WAIT_S=30
"$R" "$B" landed h497_a_keys_history p1-history-landed-run1 H497_CHAIN=10000
echo done > "$S/batch1.done"
