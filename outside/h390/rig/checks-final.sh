#!/bin/bash
# Outside seat h390: the local checks on the branch's last prototype commit.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
date -u +%H:%M:%SZ
git rev-parse HEAD
cargo fmt --all -- --check 2>&1 | tail -5
echo "fmt exit=${PIPESTATUS[0]}"
cargo clippy -p portable-gateway --all-targets --all-features --locked 2>&1 | tail -3
echo "clippy exit=${PIPESTATUS[0]}"
cargo test -p portable-gateway --locked 2>&1 | grep "test result\|Running"
echo "crate tests exit=${PIPESTATUS[0]}"
cargo test -p daemon --test portable_gateway --locked 2>&1 | grep "test result"
echo "portable_gateway exit=${PIPESTATUS[0]}"
scripts/forbid-comment-markers.sh 2>&1 | tail -2
echo "comment markers exit=${PIPESTATUS[0]}"
date -u +%H:%M:%SZ
echo CHECKS-DONE
