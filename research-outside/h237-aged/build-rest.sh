#!/bin/bash
# Seat h237: the README's Install steps behind the cargo build, run in the checkout; tarballs and an install under the scratch directory.
export PATH=/opt/node/line-24/bin:$PATH
set -ex
S=$1
cd /data/tsw/checkout
node --version; bun --version; npm --version
bun install --frozen-lockfile
bun run --cwd packages/shm-native build:native
bun run build
bun run inputs:fetch
bun run payload:release
mkdir -p $S/tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination $S/tarballs)
done
ls -la $S/tarballs
mkdir -p $S/inst
cat > $S/inst/package.json <<JSON
{
  "name": "eidnara-install",
  "private": true,
  "dependencies": {
    "@eidnara/cli": "file:$S/tarballs/eidnara-cli-0.1.0.tgz",
    "@eidnara/pi": "file:$S/tarballs/eidnara-pi-0.1.0.tgz",
    "@eidnara/opencode": "file:$S/tarballs/eidnara-opencode-0.1.0.tgz"
  },
  "overrides": {
    "@eidnara/shm-native": "file:$S/tarballs/eidnara-shm-native-0.1.0.tgz",
    "@eidnara/host-linux-x64-gnu": "file:$S/tarballs/eidnara-host-linux-x64-gnu-0.1.0.tgz"
  }
}
JSON
echo BUILD-REST-DONE
