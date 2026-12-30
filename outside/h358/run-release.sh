#!/bin/sh
# Outside seat h358: the release's case files under each offer, and version 2's directory, on a build of the source of
# the newest product release tag, with that commit's own test seeder.
#
# The build, as the seat made it (tag eidnara-2026.12.29, 64398ec5b):
#   git worktree add --detach <scratch>/tag eidnara-2026.12.29
#   (cd <scratch>/tag && CARGO_TARGET_DIR=<a target directory of that worktree's own> \
#      cargo build --locked --workspace --all-features --bin eidnara-host --example test_seeder)
#   copy target/debug/eidnara-host and target/debug/examples/test_seeder to <bin dir>
# Give the worktree a target directory of its own. The seat built it into its checkout's target directory and found
# that cargo names the workspace's units alike in both checkouts: the tag's crates stood in the place of the tip's,
# cargo took them as fresh, and the tip's tests no longer compiled until every source file was touched and built again.
#
# Usage: run-release.sh <portable_build test binary of the seat's branch> <bin dir> <out dir> <scratch dir> <label>
set -eu
build=$1
bin=$2
out=$3
scratch=$4
label=$5
run() { # cases offer bound name
  TMPDIR=$scratch EIDNARA_TEST_SEEDER_BIN=$bin/test_seeder H358_HOST_BIN=$bin/eidnara-host H358_CASES=$1 H358_OFFER=$2 \
    H358_BOUND=$3 H358_OUT="$out/$label.$4" "$build" outside_h358::h358_run_on_a_build_of_another_commit --exact --nocapture 2>&1 |
    grep -e '^h358 ' -e 'panicked' -e 'FAILED' | sed "s|$out/||"
}
run v1 1 '' offer-1
run v1 2 2 offer-2
run v1 1,2 2 offer-1-2
run v2 1 '' v2dir
