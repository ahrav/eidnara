#!/bin/bash
# One run of the sixteen kinds of history of seat h447: run-kinds.sh <label> [ahead]
S=/data/tsw/tmp/h447.HNCTOo
cd /data/tsw/checkout || exit 1
export TMPDIR="$S"
export H447_RECORDS="$HOME/research/outside/h447/kinds-$1.jsonl"
if [ "$2" = "ahead" ]; then export H447_AHEAD=1; fi
{ time cargo test -p daemon --test portable_build --locked a_resumed_task_beside_a_clean_run_of_itself -- --ignored --nocapture; } > "$S/kinds-$1.log" 2>&1
echo "exit=$?" >> "$S/kinds-$1.log"
cp "$S/kinds-$1.log" "$HOME/research/outside/h447/kinds-$1.log"
