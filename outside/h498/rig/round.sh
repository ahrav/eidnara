#!/bin/bash
# Seat h498: one way of turning Eidnara off and on again, with one sentence typed in a new Pi session between.
# bash round.sh <person> <label> <mark> <off command> <on command>
S=/data/tsw/tmp/h498.fuS1du
source $S/rig/p.sh "$1"; label=$2; mark=$3; off=$4; on=$5
cd $SHOP
run "$label:off-by" bash -c "$off" > /dev/null
run "$label:doctor-off" eidnara doctor --harness pi > /dev/null; echo "doctor while off: $(echo "$LAST_OUT" | grep -o 'Eidnara is disabled[^:]*' | head -1)"
walk "$label-off" $SHOP --nowait -- "Hello." "The thing of this round is $mark." > /dev/null
file=$(echo "$LAST_OUT" | head -1 | jq -r .file)
run "$label:on-by" bash -c "$on" > /dev/null
run "$label:stat-on" stat -L -c 'mtime=%y ctime=%z' $CFG > /dev/null; echo "file behind the return: $LAST_OUT"
walk "$label-on" $SHOP --session "$file" --nowait --hold 6000 --cmds "/eidnara-memory-mark list $mark --all" -- "Hello again." > /dev/null
echo "told at the reopening: $(echo "$LAST_OUT" | head -1 | jq -c .toldAtOpen | cut -c1-300)"
echo "list: $(echo "$LAST_OUT" | grep '"command"' | jq -r .said | sed -n '3p' | cut -c1-200)"
saw "$label-on" > /dev/null; echo "capture was offered: $(echo "$LAST_OUT" | jq -c 'select(.caller=="memory_capture") | .offered' | tr '\n' ' ')"
