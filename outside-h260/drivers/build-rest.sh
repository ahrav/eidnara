#!/bin/bash
# Seat h260: the README's Install steps behind the cargo build of eidnara-host, in the seat's own checkout.
# Modeled on seat h203's build-rest.sh. Writes BUILD-REST-DONE as its last line on success.
export PATH=/opt/node/line-24/bin:$PATH
set -ex
cd /data/tsw/checkout
node --version; bun --version; npm --version
bun install --frozen-lockfile
bun run --cwd packages/shm-native build:native
bun run build
bun run inputs:fetch
bun run payload:release
ls -la packages/host-linux-x64-gnu
echo BUILD-REST-DONE
