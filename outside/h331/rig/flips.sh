#!/bin/bash
# Seat h331: the eight turns of one switch, in Pi and in OpenCode: bash flips.sh <replicate>
S=/data/tsw/tmp/h331.mE2Fqf
rep=$1
cd $S/rig || exit 9
n=0
for pair in 1111:0111 1111:1011 1111:1101 1111:1110 0111:1111 1011:1111 1101:1111 1110:1111; do
  from=${pair%%:*}; to=${pair##*:}
  for harness in pi opencode; do
    n=$((n + 1))
    short=pi; [ "$harness" = opencode ] && short=oc
    cell=$short-f$from-t$to-r$rep
    port=$((18700 + rep * 50 + n))
    nohup ./flip-lane.sh "f$rep-$n" "$port" "$harness" "$from" "$to" "$cell" > "$S/lanes/$cell.log" 2>&1 &
    echo $! > "$S/lanes/$cell.pid"
    sleep 1
  done
done
echo "FLIPS-LAUNCHED $rep $(date -u +%T)"
