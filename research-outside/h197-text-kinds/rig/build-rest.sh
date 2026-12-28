#!/bin/bash
# README Install steps behind the cargo build, run in the scratch clone of seat h197.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h197.rGOd
set -ex
cd $S/src
node --version; bun --version; npm --version
bun install --frozen-lockfile
tail --pid="$(cat $S/logs/cargo-build.pid)" -f /dev/null
tail -3 $S/logs/cargo-build.log
ls -la target/release/eidnara-host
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
