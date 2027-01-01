#!/usr/bin/env bash
# seat h515: the daemon's library tests on the prototype's last commit as the repository's CI runs them (cargo nextest, profile ci), then the 20 tests
# that failed under plain `cargo test` once more by themselves under `cargo test`.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h515.PBlvGe
cd /data/tsw/checkout || exit 1
echo "== nextest: cargo nextest run --locked --profile ci -p daemon --lib at $(git rev-parse --short=10 HEAD) [$(date -u +%H:%M:%S)]" >> "$S/suites.log"
timeout 2400 cargo nextest run --locked --profile ci -p daemon --lib > "$S/suite-nextest-daemon-lib.log" 2>&1
echo "   exit=$? [$(date -u +%H:%M:%S)] $(grep -E 'Summary|tests run' "$S/suite-nextest-daemon-lib.log" | tail -2 | tr '\n' ' ' | cut -c1-400)" >> "$S/suites.log"
echo done > "$S/nextest.done"
