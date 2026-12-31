#!/bin/sh
# Outside seat h392: the rounds of both case directories on the scripted provider under each of the tree's twelve planted
# defects (crates/daemon/tests/portable_gateway/planted.rs) and under none, one process a defect and a directory.
# usage: run-planted.sh [<name of the records' directory>]
# The test program is the one that `cargo test --locked -p daemon --test portable_gateway --no-run` names. It starts no
# daemon: the providers are in memory.
out="/data/tsw/tmp/h392.HC42rX/${1:-out6}"
mkdir -p "$out/logs"
for dir in release version-2; do
  for defect in ChangedOneHop StaleContent DropsLastAtLimit SwapsTopTwo CompleteUnderBound DirectoryMaps \
    ExpiryForAnyCategory ExpiredReadsMissing CaseSensitive RebindKeepsFirst RefusedBindBinds ForeignHandleServes Inert; do
    H392_OUT="$out" H392_DIR="$dir" H392_DEFECT="$defect" \
      PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin \
      /data/tsw/checkout/target/debug/deps/portable_gateway-bd439c62781df1c3 \
      --exact planted::outside_h392::h392_rounds_on_the_planted_defects --nocapture \
      > "$out/logs/planted-$defect.$dir.log" 2>&1 &
  done
done
wait
date -u > "$out/logs/planted.done"
