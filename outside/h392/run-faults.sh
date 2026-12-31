#!/bin/sh
# Outside seat h392: the rounds of both case directories on the scripted provider under each of the seat's ten planted
# faults (crates/portable-conformance/tests/outside_h392_faults/fault.rs) and under none, one process a fault and a
# directory.
# usage: run-faults.sh [<name of the records' directory>]
# The test program is the one that `cargo test --locked -p portable-conformance --test outside_h392_faults --no-run`
# names. It starts no daemon: the providers are in memory.
out="/data/tsw/tmp/h392.HC42rX/${1:-out9}"
mkdir -p "$out/logs"
for dir in release version-2; do
  for fault in UnstableOrder SessionReuse NeighbourTakesAPlace PrefixScope QueryCache SourcesOrder \
    PositionalOperations SpaceTerm RepeatedTerm TwinDedup None; do
    H392_OUT="$out" H392_DIR="$dir" H392_FAULT="$fault" \
      PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin \
      /data/tsw/checkout/target/debug/deps/outside_h392_faults-a702799b1a976271 \
      --exact h392_rounds_on_the_seat_s_planted_faults --nocapture \
      > "$out/logs/fault-$fault.$dir.log" 2>&1 &
  done
done
wait
date -u > "$out/logs/faults.done"
