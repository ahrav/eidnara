#!/bin/bash
# Outside seat h442: the TypeScript defects, one at a time.
S=$(cat ~/research/outside/h442-scratch-path.txt)
for d in d01-publish-failure-ignored d02-boundary-ahead-of-publication d03-ack-without-application d04-previous-named-without-live-check d08-pi-row-unmarked-without-offer d11-opencode-offers-a-part-marked-not-typed; do
    "$S/work/run-ts.sh" "$d" > "$S/logs/run-ts-$d.out" 2>&1
done
date -u > "$S/logs/chain-ts.done"
