#!/bin/bash
# control.sh: the neighbours' rows with no act at all: a fresh data root c, the same 36 seeding statements, then a look
# every 3 seconds for 75 seconds (seat h407). It tells what the daemon's own work does to the lines that near.sh reads.
S=/data/tsw/tmp/h407.idhBxC
export ROOT=c OUT=$S/out3
mkdir -p $OUT
cd /data/tsw/checkout
$S/rig/host.sh c start --payload-dir $PWD/packages/host-linux-x64-gnu --payload-manifest-digest $(cat $S/digest.txt) < /dev/null > $OUT/start.txt 2>&1
sleep 2
for spec in "w-stand - 4 stand" "w-back - 4 back" "w-out - 4 out" "w-erase - 4 erase" "w-gone - 4 gone" "w-again - 4 again" "w-near - 5 near" "any $S/p/proj 4 proj" "any $S/p/pnear 3 pnear"; do $S/rig/seed.sh c $spec; done > $OUT/seed.log 2>&1
t0=$(date +%s)
for i in $(seq -w 1 25); do KEEP=$i $S/rig/near.sh "control look $i at $(( $(date +%s) - t0 )) s behind the last seeding statement" > /dev/null; sleep 3; done
echo done > $OUT/control.done
