#!/bin/sh
# run-example.sh <label> <provider> <set>: the repository's example program `client_filter` in the program's place.
D=/data/tsw/tmp/h492.ZLDs6F
export PATH=/opt/node/line-24/bin:$PATH
export TMPDIR=$D/t
export EIDNARA_TEST_SEEDER_BIN=$D/tree/target/debug/examples/test_seeder
export H492_LABEL=$1 H492_PROVIDER=$2 H492_SET=$3 H492_OUT=$D/runs/$1.json
export H492_PROGRAM='["/data/tsw/tmp/h492.ZLDs6F/tree/target/debug/examples/client_filter"]'
cd $D/tree/crates/daemon || exit 9
$D/tree/target/debug/deps/outside_h492-950d4329fa2e1c45 --nocapture > $D/runs/$1.log 2>&1
echo "exit $?" >> $D/runs/$1.log
