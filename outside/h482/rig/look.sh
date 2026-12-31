#!/bin/bash
# look.sh <tag> <label>: one look at every workspace of both data roots (seat h482).
# Line 1: the census (`workspace show` of each). Then for each neighbour: the SHA-256 (12 hex) of its rows in the two
# stores (every row that holds its scope id or one of its memories' ids, but for the table kernel.outbox, whose rows the
# daemon takes by itself with no line typed, as the control looks show) and of its bound gateway's Find and Reads.
S=/data/tsw/tmp/h482.IDlIqV
TAG=$1; LABEL=$2; A=${A:-a}; B=${B:-b}; OUT=${LOOKS:-$S/out/looks-$TAG.log}
cd $S
bun rig/dump.ts $S/$A $S/t/look-$A.jsonl > /dev/null; bun rig/dump.ts $S/$B $S/t/look-$B.jsonl > /dev/null
rows() { # root marker -> sha of the rows of the workspace whose sentences carry the marker
  local f=$S/t/look-$1.jsonl
  local scopes; scopes=$(grep "$2" $f | grep -o '"scope_id":"[^"]*"' | sort -u | cut -d'"' -f4)
  local ids; ids=$(grep "$2" $f | grep -o '"object_id":"[^"]*"' | sort -u | cut -d'"' -f4)
  { for s in $scopes $ids; do grep -F "$s" $f; done; } | grep -v '"t":"kernel.outbox"' | sort -u > $S/t/rows-$1-$2.jsonl; mkdir -p $S/t/keep; cp $S/t/rows-$1-$2.jsonl "$S/t/keep/${LABEL%% *}-$1-$2.jsonl"
  printf '%s/%s' "$(sha256sum < $S/t/rows-$1-$2.jsonl | cut -c1-12)" "$(wc -l < $S/t/rows-$1-$2.jsonl)"
}
answers() { # root ws principal dir marker
  bun rig/ask.ts "$1" "$2" "$3" "$4" "$5" 2>&1 | sha256sum | cut -c1-12
}
{
  printf '%s %s | ' "$(date -u +%H:%M:%S)" "$LABEL"; $S/rig/census.sh $TAG
  printf '   neighbours rows(sha/count) answers(sha): '
  printf '%s:beta %s %s | ' $A "$(rows $A zqNa)" "$(answers $A beta ana - zqNa)"
  printf '%s:Alpha %s %s | ' $A "$(rows $A zqLa)" "$(answers $A Alpha - - zqLa)"
  printf '%s:P/proj2 %s %s | ' $A "$(rows $A zqQa)" "$(answers $A any - $S/p-$TAG/proj2 zqQa)"
  printf "%s:${NB:-alpha} %s %s | " $B "$(rows $B zqNb)" "$(answers $B ${NB:-alpha} ana - zqNb)"
  printf '%s:gamma %s %s | ' $B "$(rows $B zqGb)" "$(answers $B gamma - - zqGb)"
  printf '%s:Q/proj2 %s %s\n' $B "$(rows $B zqRb)" "$(answers $B any - $S/q-$TAG/proj2 zqRb)"
} | tee -a $OUT
