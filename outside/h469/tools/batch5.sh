#!/bin/bash
# batch5.sh: the tip's kernel again (the sources of the measurement commit), its builds, and the kind `stale`.
S=/data/tsw/tmp/h469.GnF4qA
cd /data/tsw/checkout || exit 1
cargo build --release --locked -p daemon --example direct_host_fixture --features direct-host-fixture > $S/build-fixture-tip3.log 2>&1 || exit 2
cargo test --release --locked -p daemon --test portable_gateway --no-run > $S/build-test-tip3.log 2>&1 || exit 3
$S/run-find.sh tip-stale-a stale 0,4,8,16,24,32,80,800
$S/run-find.sh tip-stale-v2 stale 0,8,32,80 2
echo done
