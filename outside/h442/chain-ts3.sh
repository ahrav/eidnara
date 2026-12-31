#!/bin/bash
# Outside seat h442: the third run of TypeScript defects.
S=$(cat ~/research/outside/h442-scratch-path.txt)
for d in d16-failed-shrink-restores-one-reference-less d17-a-stopped-turn-is-recorded-as-sent; do
    "$S/work/run-ts.sh" "$d" > "$S/logs/run-ts-$d.out" 2>&1
done
date -u > "$S/logs/chain-ts3.done"
