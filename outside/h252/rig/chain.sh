#!/bin/bash
# Seat h252: a shipped day in a cell of its own name, then a run of steps on the same root: bash chain.sh <lane> <port> <harness> <cell> <spec.json>
S=/data/tsw/tmp/h252.y1G6YZ
lane=$1; port=$2; harness=$3; cell=$4; spec=$5
mkdir -p $S/peer-$lane
cp -n $S/peer/key.pem $S/peer/cert.pem $S/peer-$lane/
cd $S/rig || exit 9
if [ ! -f $S/peer-$lane/ready ]; then
  nohup /usr/bin/bun peer.ts $S/peer-$lane $port > $S/peer-$lane/peer.log 2>&1 &
  echo $! > $S/peer-$lane/peer.pid
  for i in $(seq 1 50); do [ -f $S/peer-$lane/ready ] && break; sleep 0.2; done
fi
echo "$(date -u +%T) lane $lane starts the shipped day of $cell"
timeout 1500 /usr/bin/bun day.ts "$lane" "$port" "$harness" ship "$cell"
echo "$(date -u +%T) lane $lane: day ended (exit $?); the steps of $spec"
timeout 1200 /usr/bin/bun steps.ts "$lane" "$port" "$spec"
echo "$(date -u +%T) lane $lane ended (exit $?)"
