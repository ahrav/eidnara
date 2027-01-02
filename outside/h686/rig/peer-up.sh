#!/bin/bash
# Seat h686: a scripted model of a lane's own. Usage: peer-up.sh <lane> <port>
S=/data/tsw/tmp/h686.6ZSzto
lane=$1; port=$2
mkdir -p $S/peer-$lane
cp -n $S/peer/key.pem $S/peer/cert.pem $S/peer-$lane/
cd $S/rig || exit 9
if [ ! -f $S/peer-$lane/ready ]; then
  nohup /opt/node/line-24/bin/node peer.ts $S/peer-$lane $port > $S/peer-$lane/peer.log 2>&1 &
  echo $! > $S/peer-$lane/peer.pid
  for i in $(seq 1 50); do [ -f $S/peer-$lane/ready ] && break; sleep 0.2; done
fi
cat $S/peer-$lane/ready
