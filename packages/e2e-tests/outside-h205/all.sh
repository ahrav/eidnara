#!/usr/bin/env bash
# Seat h205: every way by both phases by both harnesses, sixteen runs at a time. Usage: all.sh <out-dir>
set -u
out="$1"
here="$(cd "$(dirname "$0")" && pwd)"
ways="right cut shape invented-quote invented-content negation-both negation-content negation-cut merge wrong-replaces assistant-as-user file-as-rule tenfold-same tenfold-varied language-content language-quote fenced prose long-content long-quote"
for harness in pi opencode; do
  for way in $ways; do
    for phase in A B; do
      echo "$out $harness $way $phase"
    done
  done
done | xargs -P 16 -L 1 "$here/one.sh"
echo "all done $(date -u +%H:%M:%S)" > "$out/ALL.done"
