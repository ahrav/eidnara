#!/bin/sh
# Outside seat h358: the release's 49 case files under each offer on the pinned build of release 1.
# Usage: run-pinned.sh <outside_h358 test binary> <out dir> <scratch dir>
set -eu
bin=$1
out=$2
scratch=$3
run() { # offer bound label
  H358_PROVIDER=pinned H358_SCRATCH=$scratch H358_OFFER=$1 H358_BOUND=$2 H358_OUT="$out/pinned.$3" \
    H358_HOST_REVISION=outside-h358 "$bin" h358_run --exact --nocapture 2>&1 |
    grep -e '^h358 ' -e 'panicked' -e 'FAILED' || echo "h358 pinned.$3: the run printed no line"
}
run 1 '' offer-1
run 1,2 1 offer-1-2
run 2,1 1 offer-2-1
run 2 2 offer-2
