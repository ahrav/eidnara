#!/bin/bash
# Outside seat h442: the second run of TypeScript defects.
S=$(cat ~/research/outside/h442-scratch-path.txt)
for d in d08b-pi-row-unmarked-where-nothing-is-offered d13-opencode-leaves-untyped-parts-unmarked; do
    "$S/work/run-ts.sh" "$d" > "$S/logs/run-ts-$d.out" 2>&1
done
date -u > "$S/logs/chain-ts2.done"
