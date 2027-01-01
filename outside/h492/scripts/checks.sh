#!/bin/sh
# checks.sh: the local checks that the two commits of outside seat h492 can affect, each with its exit status.
D=/data/tsw/tmp/h492.ZLDs6F
export TMPDIR=$D/t
cd $D/tree || exit 9
run() { name=$1; shift; "$@" > $D/logs/check-$name.log 2>&1; echo "$name exit $?" >> $D/logs/checks.status; }
: > $D/logs/checks.status
run fmt cargo +1.98 fmt --all --check
run markers scripts/forbid-comment-markers.sh
run literals scripts/forbid-tool-literals.sh
run clippy cargo +1.98 clippy --workspace --all-targets --all-features --locked -- -D warnings
run fixture cargo +1.98 build --workspace --all-features --locked --example direct_host_fixture
run nextest cargo +1.98 nextest run --profile ci --workspace --all-features --locked -E 'package(portable-conformance) | binary(portable_build) | binary(portable_gateway)'
echo done >> $D/logs/checks.status
