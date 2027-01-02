#!/bin/bash
# The README's Install block at the tip, without `bun run inputs:fetch` (inputs taken from the release's tarball).
export PATH=/opt/node/line-24/bin:$PATH
set -e
cd /data/tsw/checkout
echo "== bun install"; date -u +%T
bun install --frozen-lockfile
echo "== shm-native build:native"; date -u +%T
bun run --cwd packages/shm-native build:native
echo "== bun run build"; date -u +%T
bun run build
echo "== payload:release"; date -u +%T
bun run payload:release
echo "== done"; date -u +%T
