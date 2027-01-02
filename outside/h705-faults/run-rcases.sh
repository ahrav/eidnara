#!/bin/bash
# Runs the read cases of a list, some at a time, each in a process of its own: run-rcases.sh <list> <rows.jsonl> <parallel>
export PATH=/opt/node/line-24/bin:$PATH
: "${H705_SCRATCH:?a scratch directory of your own}" "${H705_BIN:?the program linked with the library}"
export H705_OUT="$2"
cd "$(dirname "$0")" || exit 1
xargs -P "$3" -L 1 sh -c 'timeout 300 bun rwalk.ts "$0" "$1" "$2" 2>&1 | cut -c1-1500' < "$1"
echo "ALL CASES ENDED $(date -u +%H:%M:%S)"
