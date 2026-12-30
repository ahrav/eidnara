#!/bin/bash
# Seat h352: more captured rules for the timing at larger stores. bash more-rules.sh <first run> <last run>
# Each run is one Pi session of ten typed messages with four made-up rules each; rule numbers go on from 1000.
S=/data/tsw/tmp/h352.c4lbc3
cd $S/rig || exit 1
birds=(osprey heron tern gull plover egret wren petrel skua dunlin curlew knot avocet godwit stilt snipe)
for run in $(seq $1 $2); do
  args=()
  for m in $(seq 0 9); do
    line=""
    for k in 0 1 2 3; do
      n=$(( 1000 + (run - 1) * 40 + m * 4 + k ))
      b=${birds[$(( n % 16 ))]}
      line="$line Rule h352x$n says that step $n of the $b checklist is signed ahead of the release."
    done
    args+=("${line# }")
  done
  timeout 600 /usr/bin/bun pi-run.ts pi-more-$run $S/proj "${args[@]}" WAITCAPTURE "WAIT 12000" > $S/out/pi-more-$run.txt 2>&1
  echo "$(date -u +%T) run $run rc=$? capture=$(grep -o 'captureRequests":[0-9]*' $S/out/pi-more-$run.txt)"
done
echo "$(date -u +%T) done"
