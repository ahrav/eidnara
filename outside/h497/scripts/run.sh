#!/bin/bash
# usage: run.sh <binary> <arm> <test> <out-name> [extra env assignments...]
# runs one ignored measurement of outside seat h497 and keeps its table under ~/research/outside
bin="$1"; arm="$2"; test="$3"; out="$4"; shift 4
S=/data/tsw/tmp/h497.eRKXCT
cd /data/tsw/checkout/crates/daemon || exit 1
env TMPDIR="$S" H497_ARM="$arm" "$@" timeout 1500 "$bin" "$test" --ignored --nocapture --test-threads=1 > "$S/$out.raw" 2>&1
echo "exit=$?" >> "$S/$out.raw"
grep -E '^h497|test result|panicked|exit=' "$S/$out.raw" > "/home/tsw/research/outside/$out.tsv"
