#!/bin/bash
# One lane of seat h293: bash lane.sh <lane> <port> <harness> <arm> <cell> [turns] [flags]; a scripted model of the lane's own, then one day.
# flags: names of files, joined by commas, made in the lane's peer directory before the model starts (keepbodies).
S=/data/tsw/tmp/h293.fyB2Cg
lane=$1; port=$2; harness=$3; arm=$4; cell=$5; turns=$6; flags=$7
mkdir -p $S/peer-$lane
cp -n $S/peer/key.pem $S/peer/cert.pem $S/peer-$lane/
for f in $(echo "$flags" | tr ',' ' '); do touch "$S/peer-$lane/$f"; done
cd $S/rig || exit 9
if [ ! -f $S/peer-$lane/ready ]; then
  nohup /usr/bin/bun peer.ts $S/peer-$lane $port > $S/peer-$lane/peer.log 2>&1 &
  echo $! > $S/peer-$lane/peer.pid
  for i in $(seq 1 50); do [ -f $S/peer-$lane/ready ] && break; sleep 0.2; done
fi
echo "$(date -u +%T) lane $lane starts: $harness $arm $cell $turns $flags"
timeout 3000 /usr/bin/bun day.ts "$lane" "$port" "$harness" "$arm" "$cell" $turns
echo "$(date -u +%T) lane $lane ended: $harness $arm $cell (exit $?)"
echo "LANE-DONE $(date -u +%T)"
