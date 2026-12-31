#!/bin/sh
# The outside seat h449's start of every arm of a lattice, some at a time: each combination of on and off for the
# switches at the free positions of `arm.sh`, with every other switch on.
#   lattice.sh <scratch> <prefix of 3 bytes> <free positions, as 1234 or 123456> <arms at a time> [arguments of run.ts ...]
set -u
S=$1; PREFIX=$2; FREE=$3; PAR=$4; shift 4
K=$(cd "$(dirname "$0")" && pwd)
awk -v free="$FREE" 'BEGIN {
    k = length(free)
    for (m = 0; m < 2 ^ k; m++) {
        s = "111111"
        for (i = 1; i <= k; i++) {
            p = substr(free, i, 1) + 0
            b = int(m / 2 ^ (i - 1)) % 2
            s = substr(s, 1, p - 1) b substr(s, p + 1)
        }
        print s
    }
}' | xargs -P "$PAR" -I{} "$K/arm.sh" "$S" "$PREFIX" {} "$@"
date -u > "$S/$PREFIX.done"
