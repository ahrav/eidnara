#!/bin/bash
# One lane of seat h331: bash lane16.sh <lane> <port> <harness> <combo> [cell] [flags]; a scripted model of the lane's own, then one day.
# flags: names of files, joined by commas, that are made in the lane's peer directory before the model starts (plainsummary, obeys).
S=/data/tsw/tmp/h331.mE2Fqf
lane=$1; port=$2; harness=$3; combo=$4; cell=$5; flags=$6
mkdir -p $S/peer-$lane
cp -n $S/peer/key.pem $S/peer/cert.pem $S/peer-$lane/
for f in $(echo "$flags" | tr ',' ' '); do touch "$S/peer-$lane/$f"; done
cd $S/rig || exit 9
if [ ! -f $S/peer-$lane/ready ]; then
  nohup /usr/bin/bun peer.ts $S/peer-$lane $port > $S/peer-$lane/peer.log 2>&1 &
  echo $! > $S/peer-$lane/peer.pid
  for i in $(seq 1 50); do [ -f $S/peer-$lane/ready ] && break; sleep 0.2; done
fi
echo "$(date -u +%T) lane $lane starts: $harness $combo $cell $flags"
timeout 2400 /usr/bin/bun hour16.ts "$lane" "$port" "$harness" "$combo" $cell
echo "$(date -u +%T) lane $lane ended: $harness $combo $cell (exit $?)"
echo "LANE-DONE $(date -u +%T)"
