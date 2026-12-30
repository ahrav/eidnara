#!/usr/bin/env bash
# The noise mask: the keys (table.column and the path inside a cell) whose values differ between any two of the
# given leaf sets of one input (the A/A control).
# usage: mask.sh A1.set A2.set [A3.set ...] > mask.keys
set -euo pipefail
export LC_ALL=C
first=$1; shift
for other in "$@"; do
  ~/research/outside/h362/cmp.sh "$first" "$other" | cut -c3- | cut -f1
done | sort -u
