#!/bin/bash
# batch2.sh: builds the prototype (the fixture and the test program, release) and runs the same stages under it.
S=/data/tsw/tmp/h469.GnF4qA
cd /data/tsw/checkout || exit 1
cargo build --release --locked -p daemon --example direct_host_fixture --features direct-host-fixture > $S/build-fixture-proto.log 2>&1 || exit 2
cargo test --release --locked -p daemon --test portable_gateway --no-run > $S/build-test-proto.log 2>&1 || exit 3
$S/run-find.sh proto-retired-a retired 0,8,80,800,8000,80000,800000
$S/run-find.sh proto-foreign-a foreign 0,8,80,800,8000,80000
$S/run-find.sh proto-corr-a corr 0,8,80,800,8000,80000
$S/run-find.sh proto-filler-a filler 0,8,80,800,8000,80000
$S/run-find.sh proto-retired-v2 retired 0,8,80,800,8000,80000 2
echo done
