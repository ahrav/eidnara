#!/usr/bin/env bash
# The README's Install block, less `bun run inputs:fetch` (the inputs came from the release, by the lead's ruling).
set -euo pipefail
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout
bun run --cwd packages/shm-native build:native
bun run build
bun run payload:release
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs)
done
ls -l dist-tarballs
