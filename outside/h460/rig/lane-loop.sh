#!/bin/bash
# All runs of one lane, one behind the other: bash lane-loop.sh <lane> <cc|pi> <model> <arm> <first rep> <last rep>
lane=$1; house=$2; model=$3; arm=$4; from=$5; to=$6
S=/data/tsw/tmp/h460.7n0T02
for rep in $(seq $from $to); do
    for task in t1 t2 t3 t4 t5; do
        if [ $house = cc ]; then bash $S/rig/cc-run.sh $lane $model $arm $task $rep; else bash $S/rig/pi-task.sh $lane $model $task $rep; fi
    done
done
echo "LOOP DONE $lane $(date -u +%T)"
