#!/bin/bash
# One measurement of seat h399 on the release profile: run-release.sh <label> <test name>, with the environment's counts.
cd /data/tsw/checkout || exit 1
export TMPDIR=/data/tsw/tmp/h399.KoT2bN
export H399_RECORDS=$HOME/research/outside/h399/$1-records.jsonl
cargo test --release -p daemon --test portable_build --locked "$2" -- --ignored --nocapture > "$TMPDIR/run-$1.log" 2>&1
echo "exit=$?" >> "$TMPDIR/run-$1.log"
cp "$TMPDIR/run-$1.log" "$HOME/research/outside/h399/$1-run.log"
