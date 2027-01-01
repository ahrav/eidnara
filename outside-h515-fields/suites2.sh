#!/usr/bin/env bash
# seat h515: the suites that were not yet run on the prototype's last commit when the session was paused at 06:31 UTC, one behind the other (debug profile)
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h515.PBlvGe
cd /data/tsw/checkout || exit 1
run() { local name=$1; shift; echo "== $name: $* [$(date -u +%H:%M:%S)]" >> "$S/suites.log"; timeout 2400 "$@" > "$S/suite-$name.log" 2>&1; echo "   exit=$? [$(date -u +%H:%M:%S)] $(grep -E '^test result:' "$S/suite-$name.log" | tr '\n' ' ' | cut -c1-600)" >> "$S/suites.log"; }
echo "taken up again at $(git rev-parse --short=10 HEAD) [$(date -u +%H:%M:%S)]; the run of workspace_lifecycle above ended with the session's pause" >> "$S/suites.log"
run daemon-workspace_lifecycle cargo test --locked -p daemon --test workspace_lifecycle
run daemon-portable_isolation cargo test --locked -p daemon --test portable_isolation
run clippy cargo clippy --locked -p daemon -p portable-gateway --all-targets -- -D warnings
run daemon-lib cargo test --locked -p daemon --lib
run gateway-crate cargo test --locked -p portable-gateway
run conformance-crate cargo test --locked -p portable-conformance
echo done > "$S/suites.done"
