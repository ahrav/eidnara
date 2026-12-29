#!/bin/bash
# run-step.sh LAB NAME STEPFILE [TIMEOUT_S] [HEAD_BYTES]: hands the step module to the lab LAB under NAME and waits for its result
S=/data/tsw/tmp/h268.CwYOBU
L=$S/lab-$1; name=$2; file=$3; limit=${4:-600}
cp "/home/tsw/research/outside/h268/lab/steps/$file" "$L/in/$name.ts"
for ((i=0; i<limit*2; i++)); do
  if [ -f "$L/out/$name.ts.json" ]; then head -c ${5:-3000} "$L/out/$name.ts.json"; echo; exit 0; fi
  sleep 0.5
done
echo "TIMEOUT waiting for $name"; exit 1
