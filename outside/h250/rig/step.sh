#!/bin/bash
# Seat h250: one step of the walk behind the build. usage: step.sh <cond-dir> <nn-name> <cwd> '<command line>'
# The words go to log/<nn-name>.log; log/steps.tsv gets step, exit status, seconds, UTC start. H250_ENV names extra env files.
C=$1; name=$2; cwd=$3; shift 3
source "$C/env.sh"
for f in ${H250_ENV:-}; do source "$f"; done
cd "$cwd" || { echo "no directory $cwd"; printf "%s\t9\t0\t%s\n" "$name" "$(date -u +%H:%M:%S)" >> "$C/log/steps.tsv"; exit 9; }
log="$C/log/$name.log"
t0=$(date +%s); at=$(date -u +%H:%M:%S)
printf '$ %s\n' "$*" > "$log"
${H250_SHELL:-bash} -c "$*" >> "$log" 2>&1 </dev/null; rc=$?
printf '%s\t%s\t%s\t%s\n' "$name" "$rc" "$(( $(date +%s) - t0 ))" "$at" >> "$C/log/steps.tsv"
sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' "$log" | tail -${H250_TAIL:-25}
echo "--- $name exit $rc"
