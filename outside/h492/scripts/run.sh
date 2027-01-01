#!/bin/sh
# run.sh <label> <provider: build|scripted|release> <set: 1|2|dir> <plant|-|env> <keeps: 0|1|2>
# One run of the rig (crates/daemon/tests/outside_h492.rs) of outside seat h492; its log and report go to runs/.
D=/data/tsw/tmp/h492.ZLDs6F
export PATH=/opt/node/line-24/bin:$PATH
label=$1; provider=$2; set=$3; plant=$4; keeps=$5
export TMPDIR=$D/t
export EIDNARA_TEST_SEEDER_BIN=$D/tree/target/debug/examples/test_seeder
export H492_LABEL=$label H492_PROVIDER=$provider H492_SET=$set H492_OUT=$D/runs/$label.json
rm -rf "$D/cache/$label"
case $plant in
  -) unset H492_PROGRAM ;;
  env) export H492_PROGRAM='["env"]' ;;
  *) export H492_PROGRAM='["/usr/bin/bun","run","/home/tsw/research/outside/h492-filter.ts"]'
     export H492_ENV="{\"H492_PLANT\":\"$plant\",\"H492_KEEPS\":\"$keeps\",\"H492_LEAVES\":\"${H492_LEAVES:-0}\",\"H492_CACHE_DIR\":\"$D/cache/$label\"}" ;;
esac
cd $D/tree/crates/daemon || exit 9
${H492_RIG:-$D/tree/target/debug/deps/outside_h492-950d4329fa2e1c45} --nocapture > $D/runs/$label.log 2>&1
echo "exit $?" >> $D/runs/$label.log
grep -E '^h492-(counts|fail)' $D/runs/$label.log | cut -c1-400
