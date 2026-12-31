#!/bin/sh
# Outside seat h392: the rounds of one case directory on a real build of the checkout, in shards side by side.
# usage: run-tip.sh <release|version-2> <number of shards> [<name of the records' directory> [<openings of labels>]]
# The records go to /data/tsw/tmp/h392.HC42rX/<name>, `out` where none is given; the fourth argument is H392_ONLY.
# With H392_THROUGH=client in the caller's environment each run goes through the contract crate's client.
# The test program is the one that `cargo test --locked -p daemon --test portable_build --no-run` names, and the test
# seeder the example that the lane builds, so that a run starts no cargo. Each shard's daemon runs under a data root of
# its run's own, which the lane's `Build` makes in the temporary directory and removes.
dir="$1"
shards="$2"
out="/data/tsw/tmp/h392.HC42rX/${3:-out}"
only="${4:-}"
road="tip${H392_THROUGH:+-$H392_THROUGH}"
mkdir -p "$out/logs"
k=0
while [ "$k" -lt "$shards" ]; do
  H392_OUT="$out" H392_DIR="$dir" H392_SHARD="$k/$shards" H392_ONLY="$only" \
    EIDNARA_TEST_SEEDER_BIN=/data/tsw/checkout/target/debug/examples/test_seeder \
    PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin \
    /data/tsw/checkout/target/debug/deps/portable_build-cd4305a6326b726b \
    --exact outside_h392::h392_rounds_on_a_real_build --nocapture \
    > "$out/logs/$road.$dir.$k.log" 2>&1 &
  k=$((k + 1))
done
wait
date -u > "$out/logs/$road.$dir.done"
