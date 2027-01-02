#!/bin/sh
# The checks of outside seat h716 on the prototype's third form (a hand-in of equal fields owes no truncation of the log).
set -u
cd /data/tsw/checkout || exit 1
PATH=/opt/node/line-24/bin:$PATH
export PATH
OUT=/home/tsw/research/outside/records
: > "$OUT/gates-proto3.log"
gate() {
  name="$1"; shift
  "$@" > "$OUT/gate-proto3-$name.log" 2>&1
  echo "$name exit $? $(grep 'test result' "$OUT/gate-proto3-$name.log" | tail -1)" >> "$OUT/gates-proto3.log"
}
gate fmt cargo fmt --all -- --check
gate clippy cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
gate portable-build env CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --test portable_build
gate portable-gateway-references env CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --test portable_gateway host_references
gate workspace-lifecycle env CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --test workspace_lifecycle
gate kernel-routes env CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --lib kernel_routes
echo done >> "$OUT/gates-proto3.log"
