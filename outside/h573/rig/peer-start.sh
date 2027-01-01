#!/bin/bash
# Starts the scripted model of one person: bash peer-start.sh <person>
S=/data/tsw/tmp/h573.Gg9KuU
p=$1
case "$p" in p1) port=19731;; p2) port=19732;; p3) port=19733;; p4) port=19734;; p5) port=19735;; p6) port=19736;; p7) port=19737;; o1) port=19741;; *) exit 9;; esac
mkdir -p $S/peer-$p
echo setup > $S/peer-$p/cell
rm -f $S/peer-$p/ready
cd $S/rig && (nohup env PATH=/opt/node/line-24/bin:/usr/bin:/bin /usr/bin/bun $S/rig/peer.ts $S/peer-$p $port > $S/peer-$p/peer.out 2>&1 & echo $! > $S/peer-$p/pid)
for i in $(seq 1 40); do [ -f $S/peer-$p/ready ] && break; sleep 0.25; done
cat $S/peer-$p/ready
