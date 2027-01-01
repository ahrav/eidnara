#!/bin/bash
# The tree's own tests that the prototype can affect, on the seat's branch, in the seat's one build tree.
SCR=$(cat ~/research/outside/scratch-path.txt)
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
echo "## head $(git rev-parse --short HEAD) $(date -u +%H:%M:%S)"
cargo build --workspace --all-features --locked --example direct_host_fixture 2>&1 | tail -2
echo "## host-runtime $(date -u +%H:%M:%S)"
cargo nextest run --locked -p host-runtime --all-features --no-fail-fast 2>&1 | grep -E "^\s+(FAIL|TIMEOUT|SIGABRT|SIGSEGV)|Summary|tests run|Cancelling|error:" | sort | uniq -c | tail -40
echo "## portable-gateway $(date -u +%H:%M:%S)"
cargo nextest run --locked -p portable-gateway --all-features --no-fail-fast 2>&1 | grep -E "^\s+(FAIL|TIMEOUT|SIGABRT|SIGSEGV)|Summary|tests run|error:" | sort | uniq -c | tail -40
echo "## daemon portable_gateway $(date -u +%H:%M:%S)"
cargo nextest run --locked -p daemon --all-features --no-fail-fast --test portable_gateway 2>&1 | grep -E "^\s+(FAIL|TIMEOUT|SIGABRT|SIGSEGV)|Summary|tests run|error:" | sort | uniq -c | tail -80
echo "## daemon other portable files $(date -u +%H:%M:%S)"
cargo nextest run --locked -p daemon --all-features --no-fail-fast -E "binary(~portable) & !binary(=portable_gateway)" 2>&1 | grep -E "^\s+(FAIL|TIMEOUT|SIGABRT|SIGSEGV)|Summary|tests run|error:" | sort | uniq -c | tail -40
echo "## done $(date -u +%H:%M:%S)"
