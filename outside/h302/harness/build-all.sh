#!/bin/bash
# Seat h302: builds each version in the one build tree and keeps the binaries and the case files.
S=/data/tsw/tmp/h302.eBtHty
export CARGO_TARGET_DIR=$S/target
export PATH=/opt/node/line-24/bin:$PATH
cd "$S/src" || exit 1
while read -r name ref commit; do
  [ -n "$name" ] || continue
  if [ -f "$S/bin/$name/.done" ]; then echo "skip $name"; continue; fi
  start=$(date +%s)
  rm -f crates/portable-conformance/examples/grid.rs
  git checkout -q --detach "$commit" || { echo "CHECKOUT-FAILED $name"; continue; }
  cp "$S/harness/grid.rs" crates/portable-conformance/examples/grid.rs
  mkdir -p "$S/bin/$name" "$S/cases/$name"
  cargo build --locked -p daemon --bin eidnara-host > "$S/logs/build-$name-host.log" 2>&1 || echo "BUILD-FAILED $name host"
  cargo build --locked -p portable-conformance --example grid > "$S/logs/build-$name-grid.log" 2>&1 || echo "BUILD-FAILED $name grid"
  cargo build --locked -p shm-native > "$S/logs/build-$name-shm.log" 2>&1 || echo "BUILD-FAILED $name shm"
  cp "$CARGO_TARGET_DIR/debug/eidnara-host" "$S/bin/$name/eidnara-host"
  cp "$CARGO_TARGET_DIR/debug/examples/grid" "$S/bin/$name/grid"
  cp "$CARGO_TARGET_DIR/debug/libshm_native.so" "$S/bin/$name/shm_native.node"
  cargo build --locked -p daemon --features direct-host-fixture --example direct_host_fixture > "$S/logs/build-$name-fixture.log" 2>&1 || echo "BUILD-FAILED $name fixture"
  cp "$CARGO_TARGET_DIR/debug/examples/direct_host_fixture" "$S/bin/$name/direct_host_fixture"
  rm -rf "$S/cases/$name/v1" "$S/cases/$name/v2"
  cp -r crates/portable-conformance/fixtures "$S/cases/$name/v1"
  [ -d crates/portable-conformance/fixtures-version-2 ] && cp -r crates/portable-conformance/fixtures-version-2 "$S/cases/$name/v2"
  rm -f crates/portable-conformance/examples/grid.rs
  git rev-parse HEAD > "$S/bin/$name/commit"
  touch "$S/bin/$name/.done"
  echo "done $name $commit in $(( $(date +%s) - start )) s at $(date -u +%T)"
done < "$S/harness/versions.txt"
echo "ALL-BUILDS-ENDED $(date -u +%T)"
