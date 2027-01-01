#!/bin/bash
# Seat h484: the seat's test at three trees, one after the other in the one build tree: the prototype's head with the
# gateway's own tests of the tool mode and of a write; the gateway's half alone; the default branch's product code.
# The test files are the head's in each. Each stage restores the head's files.
S=/data/tsw/tmp/h484.vQjcgy
cd /data/tsw/checkout || exit 9
export PATH=/opt/node/line-24/bin:$PATH
sel='test(/^stated::/) | test(/^tools::/) | test(/^write_effects::/) | test(/^writes::/) | test(/^write_calls::/) | test(/^write_receipts::/)'
echo "== head $(git rev-parse --short HEAD) $(date -u +%T)" > $S/out/variants.log
cargo +1.98 nextest run --profile ci --locked -p daemon --test portable_gateway -E "$sel" > $S/out/tests-head.log 2>&1
echo "head exit=$?" >> $S/out/variants.log
git checkout -q origin/main -- crates/daemon/src/kernel_routes/commit.rs crates/daemon/src/memory_capture.rs
echo "== gateway's half alone (the daemon's commit.rs and memory_capture.rs as origin/main) $(date -u +%T)" >> $S/out/variants.log
git status --short >> $S/out/variants.log
cargo +1.98 nextest run --profile ci --locked -p daemon --test portable_gateway -E 'test(/^stated::/)' > $S/out/tests-gateway-half.log 2>&1
echo "gateway-half exit=$?" >> $S/out/variants.log
git checkout -q origin/main -- crates/portable-gateway/src/lib.rs crates/portable-gateway/src/tools.rs crates/portable-gateway/src/write.rs
echo "== default branch's product code $(date -u +%T)" >> $S/out/variants.log
git status --short >> $S/out/variants.log
cargo +1.98 nextest run --profile ci --locked -p daemon --test portable_gateway -E 'test(/^stated::/)' > $S/out/tests-tip.log 2>&1
echo "tip exit=$?" >> $S/out/variants.log
git checkout -q HEAD -- crates/portable-gateway/src/lib.rs crates/portable-gateway/src/tools.rs crates/portable-gateway/src/write.rs crates/daemon/src/kernel_routes/commit.rs crates/daemon/src/memory_capture.rs
git status --short >> $S/out/variants.log
echo "== restored $(date -u +%T)" >> $S/out/variants.log
