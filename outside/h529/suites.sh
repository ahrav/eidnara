#!/bin/sh
# Outside seat h529: the two whole test targets that the prototype's gateway and daemon stand under, in the profile in
# which the suite runs them, and the cases once more in that profile behind the last edit of the driver.
S="$1"
cd /data/tsw/checkout || exit 1
run() {
  name="$1"; shift
  ( "$@" > "$S/gate-$name.log" 2>&1; echo "exit $?" >> "$S/gate-$name.log" )
  echo "$name: $(tail -1 "$S/gate-$name.log") $(date -u +%H:%M:%S)" >> "$S/suites-summary.log"
}
: > "$S/suites-summary.log"
run cases-debug env H529_CASES=rolled-back,emptied cargo test --locked -p daemon --all-features --test portable_build h529_cases -- --ignored --nocapture --test-threads=1
run gateway-whole cargo test --locked -p daemon --all-features --test portable_gateway
run build-whole cargo test --locked -p daemon --all-features --test portable_build
run fmt-last cargo fmt --all -- --check
run clippy-last cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
echo "done $(date -u +%H:%M:%S)" >> "$S/suites-summary.log"
