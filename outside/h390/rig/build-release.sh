#!/bin/bash
# Outside seat h390: a release build of the daemon's binary from the branch's head, for the time of a Find alone.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
date -u +%H:%M:%SZ
git rev-parse HEAD
cargo build --release -p daemon --bin eidnara-host --locked 2>&1 | tail -3
echo "exit=${PIPESTATUS[0]}"
date -u +%H:%M:%SZ
echo RELEASE-BUILT
