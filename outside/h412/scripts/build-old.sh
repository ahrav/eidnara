#!/bin/bash
# Builds eidnara-host of the release tag eidnara-2026.12.29 in the checkout's one target directory, keeps a copy of the
# program, and builds the branch's own again.
S=/data/tsw/tmp/h412.3Lvk
export PATH=/opt/node/line-24/bin:$PATH
cd "$S/old" || exit 9
t0=$(date +%s)
CARGO_TARGET_DIR=/data/tsw/checkout/target cargo +1.98 build -p daemon --bin eidnara-host --locked || exit 1
cp /data/tsw/checkout/target/debug/eidnara-host "$S/eidnara-host-2026.12.29" || exit 2
echo "== old built in $(( $(date +%s) - t0 )) s"
cd /data/tsw/checkout || exit 9
cargo +1.98 build -p daemon --bin eidnara-host --locked || exit 3
cargo +1.98 build --locked -p portable-conformance --example resumed_task || exit 4
echo "== all built $(date -u +%H:%M:%S), $(( $(date +%s) - t0 )) s"
