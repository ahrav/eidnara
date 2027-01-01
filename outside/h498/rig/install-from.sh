#!/bin/bash
# Seat h498: the README's install for one person from a directory of five tarballs: bash install-from.sh <person> <dir of tarballs>
# As the README's update step 4 says: node_modules and package-lock.json are removed ahead of npm install.
S=/data/tsw/tmp/h498.fuS1du
source $S/rig/env.sh "$1" || exit 9
unset HTTPS_PROXY NODE_EXTRA_CA_CERTS
mkdir -p "$HOME/eidnara-install" && cd "$HOME/eidnara-install" || exit 8
T=$2
rm -rf node_modules package-lock.json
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
npm install 2>&1 | tail -3
sha256sum node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json
echo "INSTALL-FROM-DONE $1 $(date -u +%T)"
