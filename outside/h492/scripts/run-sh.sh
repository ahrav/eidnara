#!/bin/sh
# run-sh.sh <label> <provider> <set> <rig>: the shell program that ends behind a denied `end`, in the program's place.
D=/data/tsw/tmp/h492.ZLDs6F
export PATH=/opt/node/line-24/bin:$PATH
export TMPDIR=$D/t
export EIDNARA_TEST_SEEDER_BIN=$D/tree/target/debug/examples/test_seeder
export H492_LABEL=$1 H492_PROVIDER=$2 H492_SET=$3 H492_OUT=$D/runs/$1.json
export H492_PROGRAM='["sh","/home/tsw/research/outside/h492/scripts/ends-behind-a-denied-end.sh"]'
cd $D/tree/crates/daemon || exit 9
$4 --nocapture > $D/runs/$1.log 2>&1
echo "exit $?" >> $D/runs/$1.log
