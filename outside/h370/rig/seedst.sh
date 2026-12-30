#!/bin/bash
# seedst.sh <root> <label> <statement>: one seeding statement of the README, its answer kept under out/keys.txt.
S=/data/tsw/tmp/h370.YO45xI
root=$1; label=$2; st=$3
out=$($S/rig/host.sh $root gateway --seed "$st" 2>$S/t/seed.err); rc=$?
echo "$root $label rc=$rc $out $(tr '\n' ' ' < $S/t/seed.err)" | tee -a $S/out/keys.txt
