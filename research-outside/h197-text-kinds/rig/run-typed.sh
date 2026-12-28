#!/bin/bash
# run-typed.sh pi|oc <project name> [first kind] : types the twelve rules of the ten kinds into one session, one message each.
. ~/research/outside/rig/drv.sh
H=$1; P=$2; from=${3:-k01-de}; pane=${H}T-$P
tm has-session -t $pane 2>/dev/null || { open $pane $H $S/p/$P; shot $pane > $S/shots/$pane-open.txt; }
go=0
for k in k01-de k02-ja k03-ar k04-emoji k05-long k06-code k07a-nfc k07b-nfd k08-path k09-ws k10a-case k10b-case; do
  [ $k = $from ] && go=1; [ $go = 1 ] || continue
  turn $pane $pane-$k $S/kinds/rule-$k.txt
  sleep 7
done
echo "$(date -u +%T) $pane typed all; waiting=$(waiting)" | tee -a $S/shots/turns.log
