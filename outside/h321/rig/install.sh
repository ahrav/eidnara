#!/bin/bash
# One person of seat h321: the harness of the README's release into the person's npm prefix, then the README's install of Eidnara
# into a directory of its own. bash install.sh <p|o>
S=/data/tsw/tmp/h321.B1pic7
source /home/tsw/research/outside/rig/env.sh "$1" || exit 9
unset HTTPS_PROXY NODE_EXTRA_CA_CERTS
date -u +%T
case "${1:0:1}" in
  p) npm install -g --ignore-scripts @earendil-works/pi-coding-agent@1.10.0 2>&1 | tail -3; pi --version ;;
  o) npm install -g opencode-ai@1.19.6 2>&1 | tail -3; opencode --version ;;
esac
mkdir -p "$HOME/eidnara-install" && cd "$HOME/eidnara-install" || exit 8
T=${EID_TARBALLS:-/data/tsw/checkout/dist-tarballs}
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
