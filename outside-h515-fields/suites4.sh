#!/usr/bin/env bash
# seat h515: the checks on the prototype's fourth commit, one behind the other (debug profile)
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h515.PBlvGe
cd /data/tsw/checkout || exit 1
head=$(git rev-parse --short=10 HEAD)
step() { local name=$1; shift; echo "== $name at $head: $* [$(date -u +%H:%M:%S)]" >> "$S/suites.log"; timeout 2400 "$@" > "$S/suite4-$name.log" 2>&1; echo "   exit=$? [$(date -u +%H:%M:%S)] $(grep -E 'Summary \[|^test result:' "$S/suite4-$name.log" | tail -4 | tr '\n' ' ' | cut -c1-500)" >> "$S/suites.log"; }
step fmt cargo fmt --all -- --check
step nextest-daemon cargo nextest run --locked --profile ci -p daemon --lib --test portable_gateway --test workspace_lifecycle --test portable_isolation --test kernel_routes --test kernel_read_lifetime --test memory_reviewer_wire --test capture_clock --test principal_records --test projects --test direct_host
step nextest-gateway-conformance cargo nextest run --locked --profile ci -p portable-gateway -p portable-conformance
step clippy-ci cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" step docs-ci cargo doc --workspace --no-deps --all-features --locked
echo done > "$S/suites4.done"
