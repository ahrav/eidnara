#!/bin/bash
# One lane of seat h450: bash lane.sh <lane> <port> <script.ts> <cell> [<cell> ...]; a scripted model of the lane's own, then each cell in turn.
S=/data/tsw/tmp/h450.uJaZqH
lane=$1; port=$2; script=$3; shift 3
mkdir -p $S/peer-$lane
cp -n $S/peer/key.pem $S/peer/cert.pem $S/peer-$lane/
cd $S/rig || exit 9
if [ ! -f $S/peer-$lane/ready ]; then
  nohup /usr/bin/bun peer.ts $S/peer-$lane $port > $S/peer-$lane/peer.log 2>&1 &
  echo $! > $S/peer-$lane/peer.pid
  for i in $(seq 1 50); do [ -f $S/peer-$lane/ready ] && break; sleep 0.2; done
fi
for cell in "$@"; do
  echo "$(date -u +%T) lane $lane starts: $cell"
  timeout 2400 /usr/bin/bun $script "$lane" "$port" "$cell"
  echo "$(date -u +%T) lane $lane ended: $cell (exit $?)"
done
echo "LANE-DONE $(date -u +%T)"
