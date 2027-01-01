#!/usr/bin/env bash
# seat h515: the daemon's library tests under plain `cargo test` at the tip 4f7f3d729b, for the 20 tests that end at their watchdogs
# under plain `cargo test` on the prototype's last commit; the checkout ends on the seat's branch again.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h515.PBlvGe
cd /data/tsw/checkout || exit 1
git checkout -q --detach 4f7f3d729b || exit 1
echo "== baseline at the tip: cargo test --locked -p daemon --lib at $(git rev-parse --short=10 HEAD) [$(date -u +%H:%M:%S)]" >> "$S/suites.log"
timeout 2400 cargo test --locked -p daemon --lib > "$S/suite-baseline-daemon-lib.log" 2>&1
echo "   exit=$? [$(date -u +%H:%M:%S)] $(grep -E '^test result:' "$S/suite-baseline-daemon-lib.log" | tr '\n' ' ')" >> "$S/suites.log"
git switch -q eid-outside/eid-1/outside-h515-fields
echo "   the checkout stands at $(git rev-parse --short=10 HEAD) on $(git branch --show-current) again [$(date -u +%H:%M:%S)]" >> "$S/suites.log"
echo done > "$S/baseline.done"
