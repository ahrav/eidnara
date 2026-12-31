#!/bin/bash
# The cost instrument of seat h447 at three project sizes, one behind another, with nothing else running: run-cost.sh <run>
S=/data/tsw/tmp/h447.HNCTOo
for fill in 10 1000 10000; do
  H447_FILL=$fill H447_TURNS=20 H447_SINCE=0,1,10,100 "$S/run-one.sh" "cost-$fill-$1" the_mark_s_cost_by_project_size_and_by_records_since
done
echo done > "$S/cost-$1.done"
