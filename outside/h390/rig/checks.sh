#!/bin/bash
# Outside seat h390: the local checks of the prototype: format, clippy of the changed crate, the daemon's gateway tests.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
date -u +%H:%M:%SZ
cargo fmt --all -- --check 2>&1 | tail -30
echo "fmt exit=${PIPESTATUS[0]}"
date -u +%H:%M:%SZ
cargo clippy -p portable-gateway --all-targets --all-features --locked 2>&1 | tail -30
echo "clippy exit=${PIPESTATUS[0]}"
date -u +%H:%M:%SZ
cargo test -p daemon --test portable_gateway --locked 2>&1 | tail -30
echo "portable_gateway exit=${PIPESTATUS[0]}"
date -u +%H:%M:%SZ
echo CHECKS-DONE
