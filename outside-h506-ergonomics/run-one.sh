#!/bin/bash
# Runs the reference client against the stand-in gateway in one mode and writes what a person at the terminal gets:
# standard output, standard error, the exit status and the seconds. Usage: run-one.sh <client> <mode> <out dir>.
client=$1; mode=$2; out=$3
here=$(cd "$(dirname "$0")" && pwd)
start=$(date +%s.%N)
"$client" ws-1 harbor "$here/standin.sh" "$mode" > "$out/$mode.stdout" 2> "$out/$mode.stderr"
status=$?
end=$(date +%s.%N)
printf '%s\n' "$status" > "$out/$mode.status"
awk -v s="$start" -v e="$end" 'BEGIN { printf "%.2f\n", e - s }' > "$out/$mode.seconds"
