#!/bin/bash
# Phase A of the old machine: the typed lines of one project, one a turn. layA.sh <project> <pane> [first line]
. /home/tsw/research/outside/rig/drv.sh
p=$1; ses=$2; from=${3:-1}; H=$(home_of mara); SAYWAIT=1
tm mara has-session -t $ses 2>/dev/null || popen mara $ses $H/work/$p 10
n=0
while IFS= read -r line; do
  n=$((n+1)); [ $n -lt $from ] && continue
  say mara $ses m-$p-a$(printf %02d $n) "$line" > /dev/null
done < $R/rig/gen/turnsA-$p.txt
echo "layA $p done $(date -u +%T)"
