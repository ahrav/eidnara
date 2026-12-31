#!/bin/sh
# The outside seat h419's second pass of its rows at the branch's head, where a row holds its own parts and the scorer
# counts them: the batches 1 and 2 at once, then 3 and 6, then 5. The scratch directory is one of the first pass's
# length, since a request holds its arm's path.
#   final.sh <scratch>
S=$1
K=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$S/logs"
"$K/batch-1.sh" "$S" > "$S/logs/batch-1.log" 2>&1 &
"$K/batch-2.sh" "$S" > "$S/logs/batch-2.log" 2>&1 &
wait
"$K/batch-3.sh" "$S" > "$S/logs/batch-3.log" 2>&1 &
"$K/batch-6.sh" "$S" > "$S/logs/batch-6.log" 2>&1 &
wait
"$K/batch-5.sh" "$S" > "$S/logs/batch-5.log" 2>&1
date -u > "$S/final.done"
