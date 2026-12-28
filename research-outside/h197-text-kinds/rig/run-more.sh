#!/bin/bash
# run-more.sh pi|oc <project>: the two added kinds, the extra searches, the four corrections, then a new session and the list.
. ~/research/outside/rig/drv.sh
H=$1; P=$2; T=${H}T-$P; N=${H}N-$P
for k in k11-hi k12-th; do turn $T $T-$k $S/kinds/rule-$k.txt; sleep 7; done
echo "$N extra-searches first-tool-line=$(ntool)" | tee -a $S/shots/turns.log
Q=$S/kinds/finds-extra.json; n=$(jq length $Q)
for i in $(seq 0 $((n-1))); do
  label=$(jq -r ".[$i].label" $Q); query=$(jq -r ".[$i].find.query" $Q)
  say $N "$N-search-$label" "H197SEARCH $query" tool
done
for k in k01-de k02-ja k07a-nfc k10a-case; do turn $T $T-corr-$k $S/kinds/corr-$k.txt; sleep 8; done
sleep 6
N2=${H}N2-$P
open $N2 $H $S/p/$P
say $N2 $N2-hello "Hello again."
echo "$N2 hello seq=$(lastseq)" | tee -a $S/shots/turns.log
for page in 1 2 3 4 5; do
  tm send-keys -t $N2 -l "/eidnara-memory-mark list $page"; sleep 0.6; tm send-keys -t $N2 Enter; sleep 3
  shot $N2 > $S/shots/$N2-list-$page.txt
  [ $H = oc ] && { tm send-keys -t $N2 Escape; sleep 0.5; }
done
echo "$(date -u +%T) $H $P more done" | tee -a $S/shots/turns.log
