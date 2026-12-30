#!/usr/bin/env bash
# Builds one release of Eidnara by the README's Install section and packs its five tarballs.
# usage: build.sh <tag> <out-dir-for-tarballs>
set -euo pipefail
export PATH=/opt/node/line-24/bin:$PATH
tag="$1"; out="$2"
cd /data/tsw/checkout
git checkout --detach "$tag"
date -u
bun install --frozen-lockfile
cargo build --release -p daemon --bin eidnara-host --locked
bun run --cwd packages/shm-native build:native
bun run build
bun run inputs:fetch
bun run payload:release
rm -rf dist-tarballs && mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs)
done
mkdir -p "$out" && cp dist-tarballs/*.tgz "$out/"
ls -la "$out"
date -u
echo BUILD-DONE
