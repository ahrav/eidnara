#!/bin/bash
# Runs the typed walk as its header says, from packages/e2e-tests, with TMPDIR set to a directory of the run.
# $1 = scratch, $2 = name of the run. Stamps each line of standard output and standard error with the second it came.
S=$1; N=$2
export PATH=/opt/node/line-24/bin:$PATH
export XDG_CACHE_HOME=$S/cache
mkdir -p "$S/w" "$S/cache" "$S/runs/$N"
chmod 700 "$S/w" "$S/cache"
cd /data/tsw/checkout/packages/e2e-tests
stamp() { while IFS= read -r line; do printf '%s %s\n' "$(date -u +%H:%M:%S)" "$line"; done; }
date -u +%s > "$S/runs/$N/start"
TMPDIR=$S/w bun scripts/typed-walk.ts > >(stamp > "$S/runs/$N/stdout.log") 2> >(stamp > "$S/runs/$N/stderr.log")
echo $? > "$S/runs/$N/status"
date -u +%s > "$S/runs/$N/end"
