#!/bin/bash
# One lane of seat h331's flips: bash flip-lane.sh <lane> <port> <harness> <from> <to> <cell>
S=/data/tsw/tmp/h331.mE2Fqf
lane=$1; port=$2; harness=$3; from=$4; to=$5; cell=$6
mkdir -p $S/peer-$lane
cp -n $S/peer/key.pem $S/peer/cert.pem $S/peer-$lane/
cd $S/rig || exit 9
if [ ! -f $S/peer-$lane/ready ]; then
  nohup /usr/bin/bun peer.ts $S/peer-$lane $port > $S/peer-$lane/peer.log 2>&1 &
  echo $! > $S/peer-$lane/peer.pid
  for i in $(seq 1 50); do [ -f $S/peer-$lane/ready ] && break; sleep 0.2; done
fi
echo "$(date -u +%T) lane $lane starts: $harness $from to $to $cell"
H331_PROBE=$PROBE H331_TO=$to timeout 1500 /usr/bin/bun probe16.ts "$lane" "$port" "$harness" "$from" "$cell"
echo "$(date -u +%T) lane $lane ended: $cell (exit $?)"
echo "LANE-DONE $(date -u +%T)"
