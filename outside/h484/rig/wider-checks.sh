#!/bin/bash
# Seat h484: the wider checks at the branch's head: the conformance crate's own tests, the daemon's conformance on a real
# build, its release check and its isolation set, and the whole of the daemon's tests of the gateway.
S=/data/tsw/tmp/h484.vQjcgy
cd /data/tsw/checkout || exit 9
export PATH=/opt/node/line-24/bin:$PATH
echo "== head $(git rev-parse HEAD) $(date -u +%T)" > $S/out/wider-checks.log
cargo +1.98 nextest run --profile ci --locked -p portable-conformance > $S/out/tests-wider-conformance.log 2>&1
echo "portable-conformance exit=$? $(date -u +%T)" >> $S/out/wider-checks.log
cargo +1.98 nextest run --profile ci --locked -p daemon --test portable_gateway > $S/out/tests-wider-portable-gateway.log 2>&1
echo "daemon --test portable_gateway (whole) exit=$? $(date -u +%T)" >> $S/out/wider-checks.log
cargo +1.98 nextest run --profile ci --locked -p daemon --test portable_build --test release_contract_conformance --test portable_isolation > $S/out/tests-wider-build.log 2>&1
echo "daemon --test portable_build --test release_contract_conformance --test portable_isolation exit=$? $(date -u +%T)" >> $S/out/wider-checks.log
echo done > $S/out/wider-checks.done
