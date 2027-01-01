#!/usr/bin/env bash
# seat h515: on the prototype's last commit, seven more test targets of the daemon that name what the prototype changed
# (kernel.project.show, an operator's order, a route's bind, the projects list), as CI runs them (cargo nextest, profile ci),
# then CI's own Clippy, Docs and no-default-features lines (.github/workflows/ci.yml), one behind the other.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h515.PBlvGe
cd /data/tsw/checkout || exit 1
head=$(git rev-parse --short=10 HEAD)
step() { local name=$1; shift; echo "== $name at $head: $* [$(date -u +%H:%M:%S)]" >> "$S/suites.log"; timeout 2400 "$@" > "$S/suite-$name.log" 2>&1; echo "   exit=$? [$(date -u +%H:%M:%S)] $(grep -E 'Summary \[|^test result:|warning: unused|^error' "$S/suite-$name.log" | tail -3 | tr '\n' ' ' | cut -c1-500)" >> "$S/suites.log"; }
step nextest-daemon-more cargo nextest run --locked --profile ci -p daemon --test kernel_routes --test kernel_read_lifetime --test memory_reviewer_wire --test capture_clock --test principal_records --test projects --test direct_host
step clippy-ci cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" step docs-ci cargo doc --workspace --no-deps --all-features --locked
step no-default-features cargo check --workspace --no-default-features --locked
echo done > "$S/suites3.done"
