#!/bin/sh
# checks2.sh: the tests that the two commits of outside seat h492 can affect, by their own test binaries alone.
# (A build of every test binary of the workspace took 144 GiB of this host's disk at 01:45 UTC and was stopped.)
D=/data/tsw/tmp/h492.ZLDs6F
export TMPDIR=$D/t
export EIDNARA_TEST_SEEDER_BIN=$D/tree/target/debug/examples/test_seeder
cd $D/tree || exit 9
run() { name=$1; shift; "$@" > $D/logs/check-$name.log 2>&1; echo "$name exit $?" >> $D/logs/checks.status; }
run nextest-conformance cargo +1.98 nextest run --profile ci -p portable-conformance --all-features --locked
run nextest-daemon cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_build --test portable_gateway
echo done2 >> $D/logs/checks.status
