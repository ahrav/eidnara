#!/bin/bash
# Build script of outside seat h390: install, then the daemon's binary and the fixture examples.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
set -x
date -u +%H:%M:%SZ
bun install --frozen-lockfile 2>&1 | tail -5
date -u +%H:%M:%SZ
cargo build -p daemon --bin eidnara-host --locked 2>&1 | tail -5
date -u +%H:%M:%SZ
cargo build -p daemon --example direct_host_fixture --example search_admission_records --features direct-host-fixture --locked 2>&1 | tail -5
date -u +%H:%M:%SZ
echo BUILD1-DONE
