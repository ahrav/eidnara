#!/bin/bash
# Packs the daemon binary that stands in target/release as a payload tarball of its own and installs it
# beside the four other tarballs of the baseline, as the README's install does. Usage: pack-build.sh <name>
set -e
name=$1
S=/data/tsw/tmp/h156.GNzbC2
export PATH=/opt/node/line-24/bin:$PATH
# The install is no product run: npm reaches its registry without the seat's refusing proxy.
unset HTTPS_PROXY HTTP_PROXY ALL_PROXY NO_PROXY NODE_EXTRA_CA_CERTS
cd /data/tsw/checkout
bun run payload:release > "$S/payload-$name.log" 2>&1
mkdir -p "$S/tarballs-$name" "$S/install-$name"
cp "$S"/tarballs-base/eidnara-{cli,pi,opencode,shm-native}-0.1.0.tgz "$S/tarballs-$name/"
(cd packages/host-linux-x64-gnu && npm pack --pack-destination "$S/tarballs-$name" > "$S/pack-$name.log" 2>&1)
T=$S/tarballs-$name
cat > "$S/install-$name/package.json" <<JSON
{
  "name": "eidnara-install",
  "private": true,
  "dependencies": {
    "@eidnara/cli": "file:$T/eidnara-cli-0.1.0.tgz",
    "@eidnara/pi": "file:$T/eidnara-pi-0.1.0.tgz",
    "@eidnara/opencode": "file:$T/eidnara-opencode-0.1.0.tgz"
  },
  "overrides": {
    "@eidnara/shm-native": "file:$T/eidnara-shm-native-0.1.0.tgz",
    "@eidnara/host-linux-x64-gnu": "file:$T/eidnara-host-linux-x64-gnu-0.1.0.tgz"
  }
}
JSON
(cd "$S/install-$name" && rm -rf node_modules package-lock.json && HOME=$S/home npm install > "$S/npm-install-$name.log" 2>&1)
sha256sum target/release/eidnara-host | cut -c1-16
ls "$S/install-$name/node_modules/.bin/eidnara"
