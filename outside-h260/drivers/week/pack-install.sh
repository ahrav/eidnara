#!/bin/bash
# pack-install.sh: seat h260 helper W. Packs the five packages of the built checkout into W's tarballs directory and
# installs them with npm into W's install directory, as the repository README's Install section says.
# Runs with the rig's env.sh (a HOME, cache and temporary directory of its own). Last line on success: PACK-INSTALL-DONE.
. /home/tsw/research/outside/h260/week/env.sh
set -ex
S=/data/tsw/tmp/h260.FVfAD5/w
T=$S/tarballs
I=$S/inst
mkdir -p "$T" "$I" "$HOME" "$TMPDIR" "$XDG_CACHE_HOME"
node --version; bun --version; npm --version
cd /data/tsw/checkout
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination "$T")
done
ls -la "$T"
cat > "$I/package.json" <<JSON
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
cd "$I"
npm install
ls node_modules/@eidnara
sha256sum node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json /data/tsw/checkout/packages/host-linux-x64-gnu/payload-manifest.json
echo PACK-INSTALL-DONE
