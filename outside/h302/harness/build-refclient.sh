#!/bin/bash
# Seat h302: the reference client of each build (the example reference_client of its portable-conformance crate).
S=/data/tsw/tmp/h302.eBtHty
export CARGO_TARGET_DIR=$S/target
cd "$S/src" || exit 1
while read -r name ref commit; do
  [ -n "$name" ] || continue
  git checkout -q --detach "$commit" || { echo "CHECKOUT-FAILED $name"; continue; }
  cargo build --locked -p portable-conformance --example reference_client > "$S/logs/build-$name-refclient.log" 2>&1 || echo "BUILD-FAILED $name reference_client"
  cp "$CARGO_TARGET_DIR/debug/examples/reference_client" "$S/bin/$name/reference_client"
  echo "reference_client $name built $(date -u +%T)"
done < "$S/harness/versions.txt"
git checkout -q outside-h302-system
echo "REFCLIENT-BUILDS-ENDED $(date -u +%T)"
