#!/bin/bash
# The seat's checks of the prototype behind the workspace_lifecycle target (seat h357).
cd /data/tsw/checkout || exit 1
S=$1
{
echo "== portable-gateway tests"; cargo nextest run --profile ci -p portable-gateway --all-features --locked 2>&1 | tail -3
echo "== eidnara-host bin tests"; cargo nextest run --profile ci -p daemon --all-features --locked --bin eidnara-host 2>&1 | tail -3
echo "== doc"; RUSTDOCFLAGS="-D warnings" cargo doc -p portable-gateway --no-deps --all-features --locked 2>&1 | tail -3
echo "== portable-conformance check"; cargo check -p portable-conformance --all-targets --all-features --locked 2>&1 | tail -2
echo "== done"
} > $S/checks.log 2>&1
