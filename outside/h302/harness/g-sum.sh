#!/bin/bash
# Seat h302: one line a run of joint G: cases, pass, fail, not served; then the failing cases.
S=/data/tsw/tmp/h302.eBtHty
for f in "$@"; do
  n=$(basename "$f" .json)
  if head -c 10 "$f" | grep -q GRID-ERROR; then echo "$n ERROR $(head -c 300 "$f")"; continue; fi
  [ -s "$f" ] || { echo "$n EMPTY"; continue; }
  jq -r --arg n "$n" '"\($n) cases=\(.cases|length) pass=\([.cases[]|select(.result=="pass")]|length) fail=\([.cases[]|select(.result=="fail")]|length) not_served=\([.cases[]|select(.result=="not_served")]|length)"' "$f" 2>/dev/null || echo "$n UNREADABLE $(head -c 200 "$f")"
done
