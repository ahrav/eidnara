#!/bin/sh
# The checks of outside seat h716 on its branch's head, one after the other; each line of gates.log is a check and its exit.
set -u
cd /data/tsw/checkout || exit 1
PATH=/opt/node/line-24/bin:$PATH
export PATH
OUT=/home/tsw/research/outside/records
: > "$OUT/gates.log"
gate() {
  name="$1"; shift
  "$@" > "$OUT/gate-$name.log" 2>&1
  echo "$name exit $? ($(git rev-parse --short=10 HEAD))" >> "$OUT/gates.log"
}
gate fmt cargo fmt --all -- --check
gate markers scripts/forbid-comment-markers.sh
gate literals scripts/forbid-tool-literals.sh
gate clippy cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
gate portable-build env CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --test portable_build
gate portable-gateway-references env CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --test portable_gateway host_references
gate workspace-lifecycle env CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --test workspace_lifecycle
gate kernel-routes env CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --lib kernel_routes
gate kernel env CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p kernel --all-features
gate doc env RUSTDOCFLAGS=-Dwarnings cargo doc --workspace --no-deps --all-features --locked
echo done >> "$OUT/gates.log"
