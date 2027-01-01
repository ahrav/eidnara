#!/bin/sh
# Outside seat h529: the repository's gates as .github/workflows/ci.yml runs them, and the landed suites that the
# prototype touches, each to a log of its own under the scratch directory.
S="$1"
cd /data/tsw/checkout || exit 1
run() {
  name="$1"; shift
  ( "$@" > "$S/gate-$name.log" 2>&1; echo "exit $?" >> "$S/gate-$name.log" )
  echo "$name: $(tail -1 "$S/gate-$name.log") $(date -u +%H:%M:%S)" >> "$S/gates-summary.log"
}
: > "$S/gates-summary.log"
run lifecycle cargo test --release --locked -p daemon --all-features --test workspace_lifecycle
run daemon-lib-routes cargo test --release --locked -p daemon --all-features --lib kernel_routes
run kernel cargo test --release --locked -p kernel --all-features
run fmt cargo fmt --all -- --check
run markers scripts/forbid-comment-markers.sh
run literals scripts/forbid-tool-literals.sh
run clippy cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
run doc env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked
run gateway-crate cargo test --locked -p portable-gateway --all-features
run contract-crate cargo test --locked -p portable-contract --all-features
run build-references cargo test --locked -p daemon --all-features --test portable_build host_references
run build-rule cargo test --locked -p daemon --all-features --test portable_build a_find_that_states
run gateway-references cargo test --locked -p daemon --all-features --test portable_gateway host_references
echo "done $(date -u +%H:%M:%S)" >> "$S/gates-summary.log"
