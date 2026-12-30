#!/bin/bash
# One run of the harness: run.sh <label> <provider> <fixtures> [program words...]
# H325_ROOT is a directory that holds this directory as `host`, a clone of the release's tag as `rel`,
# and the directories `runs`, `dr` (mode 700, for data roots and pipes) and `config`.
# The program's words are joined with line feeds for the harness.
S=${H325_ROOT:?the scratch root}
label=$1; provider=$2; fixtures=$3; shift 3
program=$(printf '%s\n' "$@"); program=${program%$'\n'}
[ $# -eq 0 ] && program=
cd "$S/host/suite" &&
PATH=/opt/node/line-24/bin:$PATH \
H325_PROVIDER=$provider H325_FIXTURES=$fixtures H325_PROGRAM=$program \
H325_HOST_REVISION=${H325_HOST_REVISION:-none} H325_OUT=$S/runs/$label.json \
H325_SCRATCH=$S/dr H325_CONFIG=$S/config \
CARGO_TARGET_DIR=$S/target cargo test --test joint joint_run -- --nocapture > "$S/runs/$label.log" 2>&1
echo "exit=$?" >> "$S/runs/$label.log"
