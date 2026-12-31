#!/bin/bash
# Outside seat h442: what each run of a defect ended with: the failed tests by name and the first error line.
S=$(cat ~/research/outside/h442-scratch-path.txt)
for d in "$@"; do
    echo "=== $d"
    grep -P "^$d\t" "$S/work/results.tsv" | cut -f2-5 | tr '\t' ' ' | sed 's/^/  /'
    for log in "$S/logs/$d"/*-test.log; do
        [ -f "$log" ] || continue
        echo "  -- $(basename "$log")"
        grep -E '^\(fail\)' "$log" | sort -u | sed 's/ \[[0-9.]*ms\]$//' | cut -c1-260 | sed 's/^/     /'
        grep -m3 -E '^error: ' "$log" | cut -c1-260 | sed 's/^/     first: /'
    done
    for nx in "$S/logs/$d"/nextest-*.log; do [ -f "$nx" ] || continue
        grep -E '^\s+(FAIL|TIMEOUT|SIGABRT|SIGSEGV) ' "$nx" | sed -E 's/^\s+//; s/\[ *[0-9.]+s\] *\(.*\) //' | sort -u | cut -c1-260 | sed 's/^/     /'
        grep -E '^\s+Summary' "$nx" | cut -c1-200
    done
done
