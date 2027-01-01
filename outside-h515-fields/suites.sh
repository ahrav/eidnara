#!/usr/bin/env bash
# seat h515: the existing suites that the prototype's lines can reach, on the prototype's commit, one behind the other (debug profile)
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h515.PBlvGe
cd /data/tsw/checkout || exit 1
run() { local name=$1; shift; echo "== $name: $* [$(date -u +%H:%M:%S)]" >> "$S/suites.log"; timeout 2400 "$@" > "$S/suite-$name.log" 2>&1; echo "   exit=$? [$(date -u +%H:%M:%S)] $(grep -E '^test result:' "$S/suite-$name.log" | tr '\n' ' ' | cut -c1-300)" >> "$S/suites.log"; }
echo "at $(git rev-parse --short=10 HEAD)" >> "$S/suites.log"
run gateway-lib cargo test --locked -p portable-gateway --lib
run daemon-portable_gateway cargo test --locked -p daemon --test portable_gateway
run daemon-workspace_lifecycle cargo test --locked -p daemon --test workspace_lifecycle
run daemon-portable_isolation cargo test --locked -p daemon --test portable_isolation
run clippy cargo clippy --locked -p daemon -p portable-gateway --all-targets -- -D warnings
run daemon-lib cargo test --locked -p daemon --lib
echo done > "$S/suites.done"
