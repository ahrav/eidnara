#!/bin/bash
# One lane of seat h319: bash lane.sh <lane> <port> <harness> <variant> <cell>; a scripted model of the lane's own, then one cell's day.
S=/data/tsw/tmp/h319.lLnvYC
lane=$1; port=$2; harness=$3; variant=$4; cell=$5
mkdir -p $S/peer-$lane
cp -n $S/peer/key.pem $S/peer/cert.pem $S/peer-$lane/
cd $S/rig || exit 9
if [ ! -f $S/peer-$lane/ready ]; then
  nohup /usr/bin/bun peer.ts $S/peer-$lane $port > $S/peer-$lane/peer.log 2>&1 &
  echo $! > $S/peer-$lane/peer.pid
  for i in $(seq 1 50); do [ -f $S/peer-$lane/ready ] && break; sleep 0.2; done
fi
echo "$(date -u +%T) lane $lane starts: $harness $variant $cell"
H319_TOOLS=1 timeout 2700 /usr/bin/bun cell.ts "$lane" "$port" "$harness" "$variant" "$cell"
echo "$(date -u +%T) lane $lane ended: $harness $variant $cell (exit $?)"
echo "LANE-DONE $(date -u +%T)"
