#!/bin/bash
# run-step2.sh NAME STEPFILE [TIMEOUT_S] [HEAD_BYTES] [ARG1 [ARG2 [ARG3]]]: as run-step.sh, for the second lab
L=/data/tsw/tmp/h227.VVhLF8/lab5; name=$1; file=$2; limit=${3:-600}
sed -e "s|@1@|$5|g" -e "s|@2@|$6|g" -e "s|@3@|$7|g" "/data/tsw/tmp/h227.VVhLF8/lab/steps/$file" > "$L/in/$name.ts.tmp" && mv "$L/in/$name.ts.tmp" "$L/in/$name.ts"
for ((i=0; i<limit*4; i++)); do
  if [ -f "$L/out/$name.ts.json" ]; then head -c ${4:-6000} "$L/out/$name.ts.json"; echo; exit 0; fi
  sleep 0.25
done
echo "TIMEOUT waiting for $name"; exit 1
