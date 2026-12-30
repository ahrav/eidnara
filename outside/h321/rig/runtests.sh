#!/bin/bash
# Seat h321: every test target of the daemon crate, each binary run from the crate's directory under one TMPDIR. bash runtests.sh <mode> <tmpdir> [parallel]
S=/data/tsw/tmp/h321.B1pic7
mode=$1; tmp=$2; par=${3:-10}
out=$S/tests/$mode; mkdir -p "$out"
export TMPDIR="$tmp"
cd /data/tsw/checkout/crates/daemon || exit 8
one() { b=$1; n=$(basename "$b" | sed -E 's/-[0-9a-f]{16}$//'); timeout 1200 "/data/tsw/checkout/$b" --test-threads 8 > "$2/$n.out" 2>&1; echo "$n exit $?" >> "$2/exits.txt"; }
export -f one
: > "$out/exits.txt"
xargs -a "$S/tests/bins.txt" -P "$par" -I{} bash -c 'one "$1" "$2"' _ {} "$out"
echo "TESTS-DONE $mode $(date -u +%T)"
