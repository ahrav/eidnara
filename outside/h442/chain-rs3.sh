#!/bin/bash
# Outside seat h442: the third run of Rust defects, behind the second.
S=$(cat ~/research/outside/h442-scratch-path.txt)
while [ ! -f "$S/logs/chain-rs2.done" ]; do sleep 20; done
for d in d18-daemon-takes-a-declared-row-that-no-pass-rendered; do
    "$S/work/run-nx.sh" "$d" short > "$S/logs/run-nx-$d.out" 2>&1
done
date -u > "$S/logs/chain-rs3.done"
