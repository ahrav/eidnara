#!/bin/bash
# Runs the scripted comparison several times, one run after another, each into a directory of its own.
# Seat h334 (explore, system).
#
#   [BODIES=1] [RUNNER=reader-run.ts] series2.sh <root> <prefix> <first> <count> [<cpu list for taskset, or - for none>] [<an argument of spread-run.ts> ...]
#
# A run's directory is <root>/r/<prefix><nn>, its log <root>/logs/<prefix><nn>.log. One line a run goes to
# <root>/logs/series-<prefix>.tsv: the run, its start (UTC), its exit status and its seconds. With BODIES=1 each request
# that reached the model is kept in <root>/logs/<prefix><nn>.bodies.jsonl.
set -u
root=$1; prefix=$2; first=$3; count=$4; cpus=${5:--}; shift 5 2>/dev/null || shift $#
export PATH=/opt/node/line-24/bin:$PATH
cd "$(dirname "$0")/.." || exit 1
mkdir -p "$root/r" "$root/logs"
for ((i = first; i < first + count; i++)); do
    name=$(printf '%s%02d' "$prefix" "$i")
    bodies=()
    [ "${BODIES:-}" = 1 ] && bodies=(--bodies "$root/logs/$name.bodies.jsonl")
    out="$root/r/$name"
    began=$(date -u +%Y-%m-%dT%H:%M:%SZ)
    t0=$(date +%s.%N)
    if [ "$cpus" = "-" ]; then
        bun "outside-h334/${RUNNER:-spread-run.ts}" --out "$out" "${bodies[@]}" "$@" > "$root/logs/$name.log" 2>&1
    else
        taskset -c "$cpus" bun "outside-h334/${RUNNER:-spread-run.ts}" --out "$out" "${bodies[@]}" "$@" > "$root/logs/$name.log" 2>&1
    fi
    status=$?
    t1=$(date +%s.%N)
    rm -rf "$out/arms" "$out.given"
    printf '%s\t%s\t%s\t%.1f\t%s\n' "$name" "$began" "$status" "$(echo "$t1 - $t0" | bc)" "$cpus" >> "$root/logs/series-$prefix.tsv"
done
echo done > "$root/logs/series-$prefix.done"
