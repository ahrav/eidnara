#!/bin/bash
# Outside seat h390: the binary with the prototype, then the payload anew.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
set -x
date -u +%H:%M:%SZ
cargo build -p daemon --bin eidnara-host --locked 2>&1 | tail -4
date -u +%H:%M:%SZ
bun run payload:dev 2>&1 | tail -3
date -u +%H:%M:%SZ
echo BUILD3-DONE
