#!/usr/bin/env bash
# checks-workspace.sh: the workspace's tests at the branch's head, as the campaign's tickets run cargo: --locked,
# CARGO_INCREMENTAL=0 and CARGO_PROFILE_DEV_DEBUG=0, one cargo command at a time. A watch beside it ends the run
# where less than 80 GB of the disk are free (seat h466; a first run without the two variables grew the build tree
# by 68 GB in two minutes and was ended while it compiled).
cd /data/tsw/checkout || exit 1
S=/data/tsw/tmp/h466.Y7dddt
export TMPDIR=$S/t CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
echo "head: $(git rev-parse --short=10 HEAD)"
echo "== cargo nextest run --profile ci --workspace --all-features --locked: start $(date -u +%H:%M:%S)"
cargo nextest run --profile ci --workspace --all-features --locked > "$S/out/check-ws-nextest.log" 2>&1 &
run=$!
( while kill -0 $run 2>/dev/null; do
    free=$(df --output=avail -BG /data/tsw | tail -1 | tr -dc '0-9')
    if [ "$free" -lt 80 ]; then echo "the watch ended the run at $free GB free, $(date -u +%H:%M:%S)"; pkill -TERM -P $run; kill -TERM $run; break; fi
    sleep 15
  done ) &
wait $run; rc=$?
grep -E "Summary|FAIL \[|TIMEOUT \[|^error" "$S/out/check-ws-nextest.log" | sort | uniq | head -40
echo "== rc=$rc end $(date -u +%H:%M:%S); free: $(df --output=avail -BG /data/tsw | tail -1)"
echo done > "$S/checks-ws.done"
