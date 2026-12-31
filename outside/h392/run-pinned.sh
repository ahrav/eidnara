#!/bin/sh
# Outside seat h392: the rounds of the release's case directory on the pinned build of release 1, in shards side by side.
# usage: run-pinned.sh <number of shards> [<name of the records' directory> [<openings of labels>]]
# The records go to /data/tsw/tmp/h392.HC42rX/<name>, `out` where none is given; the third argument is H392_ONLY.
# The test program is the one that `cargo test --locked -p portable-conformance --test outside_h392 --no-run` names.
# Each run's daemon has a data root of its own under /data/tsw/tmp/h392.HC42rX/p/<shard>/<run>, which the test removes
# once the daemon has stopped; the provider gives the build no configuration directory and no HOME.
shards="$1"
out="/data/tsw/tmp/h392.HC42rX/${2:-out}"
only="${3:-}"
mkdir -p "$out/logs"
k=0
while [ "$k" -lt "$shards" ]; do
  mkdir -p -m 700 "/data/tsw/tmp/h392.HC42rX/p/$k"
  H392_OUT="$out" H392_DIR=release H392_PROVIDER=pinned H392_SHARD="$k/$shards" H392_ONLY="$only" \
    H392_DATA="/data/tsw/tmp/h392.HC42rX/p/$k" \
    PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin \
    /data/tsw/checkout/target/debug/deps/outside_h392-91832445fef2da81 \
    --exact h392_rounds_on_a_provider_of_this_crate --nocapture \
    > "$out/logs/pinned.release.$k.log" 2>&1 &
  k=$((k + 1))
done
wait
date -u > "$out/logs/pinned.release.done"
