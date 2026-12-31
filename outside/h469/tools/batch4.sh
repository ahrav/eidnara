#!/bin/bash
# batch4.sh: the daemon's gateway and kernel-route tests on the prototype's kernel (release).
S=/data/tsw/tmp/h469.GnF4qA
cd /data/tsw/checkout || exit 1
cargo build --release --locked -p daemon --example direct_host_fixture --features direct-host-fixture > $S/build-fixture-proto2.log 2>&1 || exit 2
EIDNARA_DIRECT_HOST_FIXTURE_BIN=/data/tsw/checkout/target/release/examples/direct_host_fixture timeout 2400 cargo test --release --locked -p daemon --test portable_gateway --test kernel_routes --no-fail-fast > $S/runs/proto-daemon-tests.log 2>&1
echo "exit=$?" >> $S/runs/proto-daemon-tests.log
echo done
