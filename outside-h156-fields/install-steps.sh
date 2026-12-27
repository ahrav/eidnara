#!/bin/bash
# README "Install" steps at the default branch's tip, in order; each step's exit is logged.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
step() { echo "== $(date -u +%H:%M:%S) $*"; "$@"; echo "== exit $? $(date -u +%H:%M:%S)"; }
step bun install --frozen-lockfile
step bun run --cwd packages/shm-native build:native
step bun run build
step bun run inputs:fetch
step bun run payload:release
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && step npm pack --pack-destination ../../dist-tarballs)
done
echo "== done $(date -u +%H:%M:%S)"
