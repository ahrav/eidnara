#!/bin/bash
# batch3.sh: two more runs of the prototype with the store's sizes, then the tip's source again, its builds, two runs of
# it with the sizes, and the route's probe at the tip.
S=/data/tsw/tmp/h469.GnF4qA
cd /data/tsw/checkout || exit 1
$S/run-find.sh proto-retired-b retired 0,80000,800000
$S/run-find.sh proto-retired-c retired 0,80000,800000
git checkout -- crates/kernel/src/schema.rs crates/kernel/src/admission.rs || exit 4
git diff --quiet -- crates/kernel || exit 5
cargo build --release --locked -p daemon --example direct_host_fixture --features direct-host-fixture > $S/build-fixture-tip2.log 2>&1 || exit 2
cargo test --release --locked -p daemon --test portable_gateway --no-run > $S/build-test-tip2.log 2>&1 || exit 3
$S/run-find.sh tip-retired-c retired 0,80000,800000
$S/run-find.sh tip-retired-d retired 0,80000,800000
cargo test --release --locked -p daemon --test h469_route_lag -- --ignored --nocapture > $S/runs/tip-route-lag-a.log 2>&1
echo "exit=$?" >> $S/runs/tip-route-lag-a.log
echo done
