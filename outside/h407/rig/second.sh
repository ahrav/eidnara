#!/bin/bash
# second.sh: every line of the first pass once more, on the fresh data root b with a daemon of its own (seat h407).
S=/data/tsw/tmp/h407.idhBxC
export ROOT=b OUT=$S/out2 XDIR=$S/x2
mkdir -p $OUT $XDIR
cd /data/tsw/checkout
$S/rig/host.sh b start --payload-dir $PWD/packages/host-linux-x64-gnu --payload-manifest-digest $(cat $S/digest.txt) < /dev/null > $OUT/start.txt 2>&1
sleep 2
for spec in "w-stand - 4 stand" "w-back - 4 back" "w-out - 4 out" "w-erase - 4 erase" "w-gone - 4 gone" "w-again - 4 again" "w-near - 5 near" "any $S/p/proj 4 proj" "any $S/p/pnear 3 pnear"; do $S/rig/seed.sh b $spec; done > $OUT/seed.log 2>&1
$S/rig/near.sh "N00 before any act" > /dev/null
$S/rig/truth.sh "T00 before any act" opr- >> $OUT/truth.log
$S/rig/first.sh > /dev/null 2>&1
LOG=$OUT/acts.log $S/rig/t.sh A13 first "host stop" > /dev/null
LOG=$OUT/acts.log $S/rig/t.sh A14 first "host status" > /dev/null
$S/rig/truth.sh "T01 behind the first operator's acts, daemon stopped" opr-ann opr-bob opr-cyd opr-dee opr-eve opr-fay opr-gus opr-hal opr-ida opr-jon opr-kim w-stand w-back w-out w-erase w-gone w-again w-stnad w-near >> $OUT/truth.log
$S/rig/ledger.sh "L01 behind the first operator's acts, daemon stopped" > $OUT/ledger.txt
$S/rig/morning.sh > /dev/null 2>&1
$S/rig/morning2.sh > /dev/null 2>&1
$S/rig/morning3.sh > /dev/null 2>&1
$S/rig/truth.sh "T02 behind the second operator's lines" opr-ann opr-gus opr-hal opr-ida opr-zed >> $OUT/truth.log
$S/rig/ledger.sh "L02 behind the second operator's lines" >> $OUT/ledger.txt
echo done > $OUT/second.done
