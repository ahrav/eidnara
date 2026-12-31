#!/bin/bash
# One lane of seat h410: bash lane.sh <lane> <port> <cell>; a scripted model of the lane's own, then one hour.
S=/data/tsw/tmp/h410.rwXr
lane=$1; port=$2; cell=$3
mkdir -p $S/peer-$lane
cp -n $S/peer/key.pem $S/peer/cert.pem $S/peer-$lane/
cd $S/rig || exit 9
if [ ! -f $S/peer-$lane/ready ]; then
  nohup /usr/bin/bun peer.ts $S/peer-$lane $port > $S/peer-$lane/peer.log 2>&1 &
  echo $! > $S/peer-$lane/peer.pid
  for i in $(seq 1 50); do [ -f $S/peer-$lane/ready ] && break; sleep 0.2; done
fi
echo "$(date -u +%T) lane $lane starts: $cell"
timeout 2400 /usr/bin/bun edit.ts "$lane" "$port" "$cell"
echo "$(date -u +%T) lane $lane ended: $cell (exit $?)"
echo "LANE-DONE $(date -u +%T)"
