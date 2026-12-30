#!/bin/bash
# Seat h312: a second person of a harness, from the install to the look, for a second run of every cell. bash pair.sh <person>
S=/data/tsw/tmp/h312.uuFAAx
p=$1
case "$p" in p2) port=18932;; o2) port=18942;; p3) port=18933;; o3) port=18943;; *) exit 9;; esac
cd $S/rig || exit 8
mkdir -p $S/peer-$p; echo boot > $S/peer-$p/cell
(nohup /usr/bin/bun $S/rig/peer.ts $S/peer-$p $port > $S/out/peer-$p.log 2>&1 & echo $! > $S/peer-$p/pid)
bash $S/rig/install.sh $p > $S/out/install-$p.log 2>&1
bash $S/rig/setup.sh $p > $S/out/setup-run-$p.log 2>&1
timeout 600 /usr/bin/bun cells.ts $p earlier > $S/out/run-earlier-$p.log 2>&1
if [ "$p" = p2 ] || [ "$p" = p3 ]; then timeout 300 /usr/bin/bun cells.ts $p earlier 13 14 >> $S/out/run-earlier-$p.log 2>&1; all="1 2 3 4 5 6 7 8 9 10 11 12 13 14"; else timeout 300 /usr/bin/bun cells.ts $p earlier 19 20 >> $S/out/run-earlier-$p.log 2>&1; all="1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20"; fi
timeout 2400 /usr/bin/bun cells.ts $p cell $all > $S/out/run-cells-$p.log 2>&1
timeout 900 /usr/bin/bun look.ts $p first > $S/out/run-look-$p-first.log 2>&1
/usr/bin/bun table.ts $p first > $S/out/tables/$p-first.md 2>&1
echo "PAIR-DONE $p $(date -u +%T)" > $S/out/pair-$p.done
