#!/bin/bash
# run-read.sh pi|oc <project name> [queries file]: a new session; what it is given; the list; the agent's search for every query.
. ~/research/outside/rig/drv.sh
H=$1; P=$2; Q=${3:-$S/kinds/finds.json}; pane=${H}N-$P
open $pane $H $S/p/$P
say $pane $pane-hello "Hello there."
echo "$pane hello seq=$(lastseq)" >> $S/shots/turns.log
for page in 1 2 3; do
  tm send-keys -t $pane -l "/eidnara-memory-mark list $page"; sleep 0.6; tm send-keys -t $pane Enter; sleep 3
  shot $pane > $S/shots/$pane-list-$page.txt
  [ $H = oc ] && { tm send-keys -t $pane Escape; sleep 0.5; }
done
n=$(jq length $Q)
for i in $(seq 0 $((n-1))); do
  label=$(jq -r ".[$i].label" $Q); query=$(jq -r ".[$i].find.query" $Q)
  say $pane "$pane-search-$label" "H197SEARCH $query" tool
done
echo "$(date -u +%T) $pane read all" | tee -a $S/shots/turns.log
