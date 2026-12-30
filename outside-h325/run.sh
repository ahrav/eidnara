#!/bin/bash
# One run of the harness: run.sh <label> <provider> <fixtures> [program words...]
# The program's words are joined with line feeds for the harness. H325_ROAD and H325_BUILD_ID, where set, go into
# the run's joint record beside the case set, which this script names and digests.
S=${H325_ROOT:?the scratch root: this directory as host, the tag as rel, and runs, dr (mode 700), config}
label=$1; provider=$2; fixtures=$3; shift 3
program=$(printf '%s\n' "$@"); program=${program%$'\n'}
[ $# -eq 0 ] && program=
case $fixtures in v1) set_dir=crates/portable-conformance/fixtures;; v2) set_dir=crates/portable-conformance/fixtures-version-2;; *) set_dir=$fixtures;; esac
set_sha=$(cd "$S/rel/$set_dir" 2>/dev/null && ls *.json | LC_ALL=C sort | xargs cat | sha256sum | cut -d ' ' -f 1)
cd "$S/host/suite" &&
PATH=/opt/node/line-24/bin:$PATH \
H325_PROVIDER=$provider H325_FIXTURES=$fixtures H325_PROGRAM=$program \
H325_CASE_SET=$set_dir H325_CASE_SET_SHA=$set_sha H325_SUITE=${H325_SUITE:-$(git -C "$S/rel" describe --tags --always) at $(git -C "$S/rel" rev-parse --short=12 HEAD)} \
H325_HOST_REVISION=${H325_HOST_REVISION:-none} H325_OUT=$S/runs/$label.json \
H325_SCRATCH=$S/dr H325_CONFIG=$S/config \
CARGO_TARGET_DIR=$S/target cargo test --test joint joint_run -- --nocapture > "$S/runs/$label.log" 2>&1
echo "exit=$?" >> "$S/runs/$label.log"
