#!/bin/sh
# Outside seat h358: the release's 49 case files (H358_CASES=v1) under each offer on each scripted provider.
# Usage: run-scripted.sh <outside_h358 test binary> <out dir> [label suffix]; H358_FIRST=1 in the environment keeps a first Bind of version 1.
set -eu
bin=$1
out=$2
suffix=${3:-}
run() { # provider offer bound label
  H358_PROVIDER=$1 H358_OFFER=$2 H358_BOUND=$3 H358_OUT="$out/$1.$4$suffix" H358_HOST_REVISION=outside-h358 \
    "$bin" h358_run --exact --nocapture 2>&1 | grep '^h358 ' || echo "h358 $1.$4$suffix: the run printed no line"
}
for provider in scripted-1 scripted-memory-1; do
  run "$provider" 1 '' offer-1
  run "$provider" 2 2 offer-2
  run "$provider" 1,2 1 offer-1-2
done
for provider in scripted-both scripted-memory-both scripted-write; do
  run "$provider" 1 '' offer-1
  run "$provider" 2 2 offer-2
  run "$provider" 1,2 2 offer-1-2
  run "$provider" 2,1 2 offer-2-1
done
