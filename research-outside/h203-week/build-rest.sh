#!/bin/bash
# README Install steps behind the cargo build, run in the checkout (seat h203).
export PATH=/opt/node/line-24/bin:$PATH
set -ex
cd /data/tsw/checkout
node --version; bun --version; npm --version
bun install --frozen-lockfile
bun run --cwd packages/shm-native build:native
bun run build
bun run inputs:fetch
bun run payload:release
mkdir -p /data/tsw/tmp/h203.7HmyZL/tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination /data/tsw/tmp/h203.7HmyZL/tarballs)
done
ls -la /data/tsw/tmp/h203.7HmyZL/tarballs
echo BUILD-REST-DONE
