#!/bin/bash
# build.sh: the README's Install block in the one build tree (the seat's checkout), tarballs to $S/tar.
# From seat h327's rig (eid-outside/eid-1/outside-h327-usability, outside/h327/rig/build.sh), with this seat's paths.
S=/data/tsw/tmp/h337.07iL
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
cd /data/tsw/checkout || exit 9
set -e
date -u +"%T start $(git rev-parse --short HEAD)"
bun install --frozen-lockfile 2>&1 | tail -2
cargo build --release -p daemon --bin eidnara-host --locked 2>&1 | tail -3
date -u +"%T cargo done"
bun run --cwd packages/shm-native build:native 2>&1 | tail -2
bun run build 2>&1 | tail -3
bun run inputs:fetch 2>&1 | tail -3
bun run payload:release 2>&1 | tail -3
rm -rf $S/tar; mkdir -p $S/tar
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination $S/tar 2>&1 | tail -1)
done
ls -la $S/tar
date -u +"%T BUILD-DONE"
