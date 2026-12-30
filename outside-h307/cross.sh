#!/bin/bash
# Seat h307: one line a run of wave 5 (typed in Pi, asked in OpenCode): the lines of the memory block that each fresh
# OpenCode session was given, and capture's queue at the asks. Usage: outside-h307/cross.sh <runs-dir> <run> ...
dir=$1; shift
for r in "$@"; do
  back=$(jq -r 'select(.mark=="network-back") | .at' "$dir/$r/marks.jsonl" | head -n 1)
  printf "%-15s | %s | queue (read/waiting) at the return, 120 s, 180 s, behind the message: %s\n" "$r" \
    "$(jq -r --arg back "$back" 'select(.purpose=="harness_turn" and .door=="main-h1") | (if .start < $back then "home" else "+" + ((((.start|sub("\\.[0-9]+Z$";"Z")|fromdateiso8601) - ($back|sub("\\.[0-9]+Z$";"Z")|fromdateiso8601))|tostring)) + "s" end) + " lines=" + (.memLines|tostring) + " [" + .memRules + "]"' "$dir/$r/meter.jsonl" | tr '\n' ';')" \
    "$(jq -r 'select(.label=="back-quiet" or .label=="behind-the-other-harness" or .label=="behind-one-message") | (.completed|tostring)+"/"+(.pending|tostring)' "$dir/$r/watch.jsonl" | awk 'NR==1 || NR==8 || NR==12 || NR==20' | tr '\n' ' ')"
done
