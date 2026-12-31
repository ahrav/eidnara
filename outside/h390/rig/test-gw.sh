#!/bin/bash
# Outside seat h390: the gateway crate's own tests on the branch with the prototype, its order unset.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
date -u +%H:%M:%SZ
cargo test -p portable-gateway --locked 2>&1 | tail -40
echo "exit=${PIPESTATUS[0]}"
date -u +%H:%M:%SZ
