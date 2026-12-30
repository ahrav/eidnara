#!/bin/bash
# One lane of seat h319 for any script: bash lanex.sh <lane> <port> <script.ts> <args after lane and port...>
S=/data/tsw/tmp/h319.lLnvYC
lane=$1; port=$2; script=$3; shift 3
mkdir -p $S/peer-$lane
cp -n $S/peer/key.pem $S/peer/cert.pem $S/peer-$lane/
cd $S/rig || exit 9
if [ ! -f $S/peer-$lane/ready ]; then
  nohup /usr/bin/bun peer.ts $S/peer-$lane $port > $S/peer-$lane/peer.log 2>&1 &
  echo $! > $S/peer-$lane/peer.pid
  for i in $(seq 1 50); do [ -f $S/peer-$lane/ready ] && break; sleep 0.2; done
fi
echo "$(date -u +%T) lane $lane starts: $script $*"
H319_TOOLS=1 timeout 2700 /usr/bin/bun "$script" "$lane" "$port" "$@"
echo "$(date -u +%T) lane $lane ended: $script $* (exit $?)"
echo "LANE-DONE $(date -u +%T)"
