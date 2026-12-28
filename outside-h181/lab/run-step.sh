#!/bin/bash
# run-step.sh NAME FILE [TIMEOUT_S]: hands the step module FILE to the lab under NAME and waits for its result
S=$(cat /data/tsw/tmp/h181-scratch.path)
name=$1; file=$2; limit=${3:-600}
cp "$file" "$S/lab/in/$name.ts"
for ((i=0; i<limit*2; i++)); do
  if [ -f "$S/lab/out/$name.ts.json" ]; then head -c ${4:-6000} "$S/lab/out/$name.ts.json"; echo; exit 0; fi
  sleep 0.5
done
echo "TIMEOUT waiting for $name"; exit 1
