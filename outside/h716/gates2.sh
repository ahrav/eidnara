#!/bin/sh
# The checks of outside seat h716 again at a later head: the format, the two scripts, clippy and the one target that its later commits change.
set -u
cd /data/tsw/checkout || exit 1
PATH=/opt/node/line-24/bin:$PATH
export PATH
OUT=/home/tsw/research/outside/records
: > "$OUT/gates2.log"
gate() {
  name="$1"; shift
  "$@" > "$OUT/gate2-$name.log" 2>&1
  echo "$name exit $? ($(git rev-parse --short=10 HEAD))" >> "$OUT/gates2.log"
}
gate fmt cargo fmt --all -- --check
gate markers scripts/forbid-comment-markers.sh
gate literals scripts/forbid-tool-literals.sh
gate clippy cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
gate portable-build env CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --test portable_build
echo done >> "$OUT/gates2.log"
