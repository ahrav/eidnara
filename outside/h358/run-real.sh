#!/bin/sh
# Outside seat h358: the release's 49 case files under each offer on a real build of the checkout's commit.
# Usage: run-real.sh <portable_build test binary> <test seeder> <out dir> <scratch dir> [label suffix]
set -eu
bin=$1
seeder=$2
out=$3
scratch=$4
suffix=${5:-}
run() { # offer bound label
  TMPDIR=$scratch EIDNARA_TEST_SEEDER_BIN=$seeder H358_OFFER=$1 H358_BOUND=$2 H358_OUT="$out/real.$3$suffix" \
    H358_HOST_REVISION=outside-h358 "$bin" outside_h358::h358_run_on_a_real_build --exact --nocapture 2>&1 |
    grep -e '^h358 ' -e 'panicked' -e 'FAILED' || echo "h358 real.$3$suffix: the run printed no line"
}
run 1 '' offer-1
run 2 2 offer-2
run 1,2 2 offer-1-2
run 2,1 2 offer-2-1
