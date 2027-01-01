#!/usr/bin/env bash
# seat h515: the checks on the prototype's fifth commit, one behind the other (debug profile)
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h515.PBlvGe
cd /data/tsw/checkout || exit 1
head=$(git rev-parse --short=10 HEAD)
step() { local name=$1; shift; echo "== $name at $head: $* [$(date -u +%H:%M:%S)]" >> "$S/suites.log"; timeout 1500 "$@" > "$S/suite5-$name.log" 2>&1; echo "   exit=$? [$(date -u +%H:%M:%S)] $(grep -E 'Summary \[|^test result:' "$S/suite5-$name.log" | tail -4 | tr '\n' ' ' | cut -c1-500)" >> "$S/suites.log"; }
step clippy-ci cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
step nextest-daemon cargo nextest run --locked --profile ci -p daemon --lib --test portable_gateway --test workspace_lifecycle --test portable_isolation --test kernel_routes --test direct_host --test principal_records
step nextest-gateway-conformance cargo nextest run --locked --profile ci -p portable-gateway -p portable-conformance
RUSTDOCFLAGS="-D warnings" step docs-ci cargo doc --workspace --no-deps --all-features --locked
echo done > "$S/suites5.done"
