#!/bin/bash
# run-cmp.sh <env file> <project dir> <tag>: three rules, their three corrections, then what a new session is given (Pi).
. ~/research/outside/rig/drv.sh
. $1
P=$2; tag=$3; T=piC-$tag; N=piD-$tag
open $T pi $P
for k in k02-ja k13-zh k01-de; do turn $T $T-$k $S/kinds/rule-$k.txt; sleep 8; done
for k in k02-ja k13-zh k01-de; do turn $T $T-corr-$k $S/kinds/corr-$k.txt; sleep 8; done
sleep 4
open $N pi $P
say $N $N-hello "Hello, comparison $tag."
echo "$N hello seq=$(lastseq)" | tee -a $S/shots/turns.log
echo "$(date -u +%T) cmp $tag done" | tee -a $S/shots/turns.log
