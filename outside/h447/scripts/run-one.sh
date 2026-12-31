#!/bin/bash
# One instrument of seat h447 by name: run-one.sh <label> <test name> [ahead]; further settings come from the environment.
S=/data/tsw/tmp/h447.HNCTOo
cd /data/tsw/checkout || exit 1
export TMPDIR="$S"
export H447_RECORDS="$HOME/research/outside/h447/$1.jsonl"
if [ "$3" = "ahead" ]; then export H447_AHEAD=1; fi
{ time cargo test -p daemon --test portable_build --locked "$2" -- --ignored --nocapture; } > "$S/$1.log" 2>&1
echo "exit=$?" >> "$S/$1.log"
cp "$S/$1.log" "$HOME/research/outside/h447/$1.log"
