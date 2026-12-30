#!/bin/bash
# The README's install into a directory of its own, for one person: bash install.sh <person>
S=/data/tsw/tmp/h312.uuFAAx
source $S/rig/env.sh "$1" || exit 9
unset HTTPS_PROXY NODE_EXTRA_CA_CERTS
mkdir -p "$HOME/eidnara-install" && cd "$HOME/eidnara-install" || exit 8
T=/data/tsw/checkout/dist-tarballs
cat > package.json <<JSON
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
npm install 2>&1 | tail -4
echo "INSTALL-DONE $1 $(date -u +%T) exit ${PIPESTATUS[0]}"
