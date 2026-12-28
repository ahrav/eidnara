#!/bin/bash
# run-book.sh <env file> <tag>: ten searches of the agent in project tpi (Pi), for the comparison of the scan before and after.
. ~/research/outside/rig/drv.sh
. $1
tag=$2; pane=piK-$tag
open $pane pi $S/p/tpi
echo "$pane book-searches first-tool-line=$(ntool)" | tee -a $S/shots/turns.log
Q=$S/kinds/finds-book.json; n=$(jq length $Q)
for i in $(seq 0 $((n-1))); do
  label=$(jq -r ".[$i].label" $Q); query=$(jq -r ".[$i].find.query" $Q)
  say $pane "$pane-search-$label" "H197SEARCH $query" tool
done
shut $pane pi
echo "$(date -u +%T) book $tag done" | tee -a $S/shots/turns.log
