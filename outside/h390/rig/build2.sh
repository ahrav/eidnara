#!/bin/bash
# Build script 2 of outside seat h390: the locked inputs, then (behind build 1) the addon, the payload, the plugins.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
set -x
date -u +%H:%M:%SZ
bun run inputs:fetch 2>&1 | tail -15
date -u +%H:%M:%SZ
tail --pid="$(cat /data/tsw/tmp/h390.gnsvB1/build1.pid)" -f /dev/null
date -u +%H:%M:%SZ
bun run --cwd packages/shm-native build:native 2>&1 | tail -5
bun run --cwd packages/shm-native build:js 2>&1 | tail -5
date -u +%H:%M:%SZ
bun run payload:dev 2>&1 | tail -15
date -u +%H:%M:%SZ
bun run --cwd packages/opencode-plugin build 2>&1 | tail -5
bun run --cwd packages/e2e-tests ensure:pi-dist 2>&1 | tail -5
date -u +%H:%M:%SZ
echo BUILD2-DONE
