#!/bin/sh
# checks3.sh: the local checks on the second prototype of outside seat h492 (the form's change, its page, the README).
D=/data/tsw/tmp/h492.ZLDs6F
export PATH=/opt/node/line-24/bin:$PATH
export TMPDIR=$D/t
export EIDNARA_TEST_SEEDER_BIN=$D/tree/target/debug/examples/test_seeder
cd $D/tree || exit 9
run() { name=$1; shift; "$@" > $D/logs/check4-$name.log 2>&1; echo "$name exit $?" >> $D/logs/checks4.status; }
: > $D/logs/checks4.status
run fmt cargo +1.98 fmt --all --check
run markers scripts/forbid-comment-markers.sh
run literals scripts/forbid-tool-literals.sh
run anchors bun scripts/check-doc-anchors.ts HEAD^1
run clippy cargo +1.98 clippy --workspace --all-targets --all-features --locked -- -D warnings
run doc env RUSTDOCFLAGS="-D warnings" cargo +1.98 doc -p portable-conformance --no-deps --all-features --locked
run nextest-conformance cargo +1.98 nextest run --profile ci -p portable-conformance --all-features --locked
run nextest-daemon cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_build --test portable_gateway
echo done4 >> $D/logs/checks4.status
