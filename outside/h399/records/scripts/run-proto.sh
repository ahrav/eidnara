#!/bin/bash
# The instrument of seat h399 with its three arms, on the build of the checkout.
cd /data/tsw/checkout || exit 1
export TMPDIR=/data/tsw/tmp/h399.KoT2bN
export H399_RECORDS=$HOME/research/outside/h399/$1-records.jsonl
cargo test -p daemon --test portable_build --locked a_resumed_task_beside_a_clean_run_of_itself -- --ignored --nocapture > "$TMPDIR/run-$1.log" 2>&1
echo "exit=$?" >> "$TMPDIR/run-$1.log"
cp "$TMPDIR/run-$1.log" "$HOME/research/outside/h399/$1-run.log"
