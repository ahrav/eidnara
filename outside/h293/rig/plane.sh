#!/bin/bash
# One probe of seat h293: bash plane.sh <lane> <port> <harness> <probe> <cell>; a scripted model of the lane's own, then the probe.
S=/data/tsw/tmp/h293.fyB2Cg
lane=$1; port=$2; harness=$3; probe=$4; cell=$5
mkdir -p $S/peer-$lane
cp -n $S/peer/key.pem $S/peer/cert.pem $S/peer-$lane/
touch $S/peer-$lane/keepbodies
cd $S/rig || exit 9
if [ ! -f $S/peer-$lane/ready ]; then
  nohup /usr/bin/bun peer.ts $S/peer-$lane $port > $S/peer-$lane/peer.log 2>&1 &
  echo $! > $S/peer-$lane/peer.pid
  for i in $(seq 1 50); do [ -f $S/peer-$lane/ready ] && break; sleep 0.2; done
fi
echo "$(date -u +%T) lane $lane starts: $harness $probe $cell"
H293_VARIANT=3 timeout 1500 /usr/bin/bun probe.ts "$lane" "$port" "$harness" "$probe" "$cell"
echo "$(date -u +%T) lane $lane ended: $harness $probe $cell (exit $?)"
echo "LANE-DONE $(date -u +%T)"
