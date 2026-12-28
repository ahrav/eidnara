#!/bin/bash
# README Install steps after the cargo build, run in the scratch clone.
export PATH=/opt/node/line-24/bin:$PATH
set -ex
cd /data/tsw/tmp/h185.lktZ/src
node --version; bun --version; npm --version
bun install --frozen-lockfile
bun run --cwd packages/shm-native build:native
bun run build
bun run inputs:fetch
bun run payload:release
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs)
done
ls -la dist-tarballs
echo BUILD-REST-DONE
