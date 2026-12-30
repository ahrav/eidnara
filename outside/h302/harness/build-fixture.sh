#!/bin/bash
# Seat h302: the direct-host fixture of each build (the daemon's example, feature direct-host-fixture).
S=/data/tsw/tmp/h302.eBtHty
export CARGO_TARGET_DIR=$S/target
cd "$S/src" || exit 1
while read -r name ref commit; do
  [ -n "$name" ] || continue
  git checkout -q --detach "$commit" || { echo "CHECKOUT-FAILED $name"; continue; }
  cargo build --locked -p daemon --features direct-host-fixture --example direct_host_fixture > "$S/logs/build-$name-fixture2.log" 2>&1 || echo "BUILD-FAILED $name fixture"
  cp "$CARGO_TARGET_DIR/debug/examples/direct_host_fixture" "$S/bin/$name/direct_host_fixture"
  echo "fixture $name built $(date -u +%T)"
done < "$S/harness/versions.txt"
git checkout -q outside-h302-system
echo "FIXTURE-BUILDS-ENDED $(date -u +%T)"
