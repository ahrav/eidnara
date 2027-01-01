#!/bin/bash
# Seat h484: the checks at the branch's head, one after the other in the one build tree.
S=/data/tsw/tmp/h484.vQjcgy
cd /data/tsw/checkout || exit 9
export PATH=/opt/node/line-24/bin:$PATH
echo "== head $(git rev-parse HEAD) $(date -u +%T)" > $S/out/final-checks.log
cargo +1.98 nextest run --profile ci --locked -p daemon --test portable_gateway -E 'test(/^stated::/) | test(/^tools::/) | test(/^write_effects::/) | test(/^writes::/) | test(/^write_calls::/) | test(/^write_receipts::/)' > $S/out/tests-final.log 2>&1
echo "tests exit=$? $(date -u +%T)" >> $S/out/final-checks.log
cargo +1.98 nextest run --profile ci --locked -p portable-gateway -p portable-contract > $S/out/tests-final-gateway-crate.log 2>&1
echo "gateway and contract crates' tests exit=$? $(date -u +%T)" >> $S/out/final-checks.log
cargo +1.98 clippy --locked -p daemon -p portable-gateway --all-targets --all-features -- -D warnings > $S/out/clippy-final.log 2>&1
echo "clippy exit=$? $(date -u +%T)" >> $S/out/final-checks.log
