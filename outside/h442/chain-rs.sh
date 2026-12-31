#!/bin/bash
# Outside seat h442: the Rust defects, one at a time.
S=$(cat ~/research/outside/h442-scratch-path.txt)
for d in d09-tool-output-admitted-as-the-users d10-not-typed-text-admitted-as-the-users d06-daemon-keeps-from-any-named-revision d07-daemon-keeps-across-a-revert-epoch d12-untyped-text-served-as-the-users-message; do
    "$S/work/run-nx.sh" "$d" short > "$S/logs/run-nx-$d.out" 2>&1
done
date -u > "$S/logs/chain-rs.done"
