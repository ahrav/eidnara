#!/bin/bash
# One measurement of seat h399 on the build of the checkout: run-one.sh <label> <test name>, with the environment's counts.
cd /data/tsw/checkout || exit 1
export TMPDIR=/data/tsw/tmp/h399.KoT2bN
export H399_RECORDS=$HOME/research/outside/h399/$1-records.jsonl
cargo test -p daemon --test portable_build --locked "$2" -- --ignored --nocapture > "$TMPDIR/run-$1.log" 2>&1
echo "exit=$?" >> "$TMPDIR/run-$1.log"
cp "$TMPDIR/run-$1.log" "$HOME/research/outside/h399/$1-run.log"
