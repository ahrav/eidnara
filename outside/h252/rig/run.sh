#!/bin/bash
# One run of typed steps of seat h252: bash run.sh <lane> <port> <spec.json>; the lane's scripted model is started where it is not up.
S=/data/tsw/tmp/h252.y1G6YZ
lane=$1; port=$2; spec=$3
mkdir -p $S/peer-$lane
cp -n $S/peer/key.pem $S/peer/cert.pem $S/peer-$lane/
cd $S/rig || exit 9
if [ ! -f $S/peer-$lane/ready ]; then
  nohup /usr/bin/bun peer.ts $S/peer-$lane $port > $S/peer-$lane/peer.log 2>&1 &
  echo $! > $S/peer-$lane/peer.pid
  for i in $(seq 1 50); do [ -f $S/peer-$lane/ready ] && break; sleep 0.2; done
fi
echo "$(date -u +%T) lane $lane starts: $spec"
timeout 900 /usr/bin/bun steps.ts "$lane" "$port" "$spec"
echo "$(date -u +%T) lane $lane ended: $spec (exit $?)"
