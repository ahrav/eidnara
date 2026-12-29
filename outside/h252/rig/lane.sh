#!/bin/bash
# One lane of seat h252: bash lane.sh <lane> <port> <harness> <wish>; a scripted model of the lane's own, then one day.
S=/data/tsw/tmp/h252.y1G6YZ
lane=$1; port=$2; harness=$3; wish=$4
mkdir -p $S/peer-$lane
cp -n $S/peer/key.pem $S/peer/cert.pem $S/peer-$lane/
cd $S/rig || exit 9
if [ ! -f $S/peer-$lane/ready ]; then
  nohup /usr/bin/bun peer.ts $S/peer-$lane $port > $S/peer-$lane/peer.log 2>&1 &
  echo $! > $S/peer-$lane/peer.pid
  for i in $(seq 1 50); do [ -f $S/peer-$lane/ready ] && break; sleep 0.2; done
fi
echo "$(date -u +%T) lane $lane starts: $harness $wish"
timeout 1500 /usr/bin/bun day.ts "$lane" "$port" "$harness" "$wish"
echo "$(date -u +%T) lane $lane ended: $harness $wish (exit $?)"
echo "LANE-DONE $(date -u +%T)"
