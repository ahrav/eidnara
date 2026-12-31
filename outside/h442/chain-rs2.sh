#!/bin/bash
# Outside seat h442: the second run of Rust defects, behind the first.
S=$(cat ~/research/outside/h442-scratch-path.txt)
while [ ! -f "$S/logs/chain-rs.done" ]; do sleep 20; done
for d in d14-pi-shell-output-read-as-the-users-message d15-pi-derived-rows-read-as-the-users-message; do
    "$S/work/run-nx.sh" "$d" short > "$S/logs/run-nx-$d.out" 2>&1
done
date -u > "$S/logs/chain-rs2.done"
