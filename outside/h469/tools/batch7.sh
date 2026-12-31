#!/bin/bash
# batch7.sh: clippy of the gateway crate and the daemon's process-level tests of the tool mode with the wording prototype.
S=/data/tsw/tmp/h469.GnF4qA
cd /data/tsw/checkout || exit 1
timeout 1500 cargo clippy --release --locked -p portable-gateway --all-targets --all-features -- -D warnings > $S/runs/clippy-gateway.log 2>&1
echo "exit=$?" >> $S/runs/clippy-gateway.log
EIDNARA_DIRECT_HOST_FIXTURE_BIN=/data/tsw/checkout/target/release/examples/direct_host_fixture timeout 2400 cargo test --release --locked -p daemon --test portable_gateway --no-fail-fast -- tools:: > $S/runs/proto-tools-process.log 2>&1
echo "exit=$?" >> $S/runs/proto-tools-process.log
echo done
