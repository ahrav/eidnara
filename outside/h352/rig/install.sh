#!/bin/bash
# The README's Install block behind the build (seat h352): five tarballs, an install directory, Pi 1.12.0 beside it.
source /data/tsw/tmp/h352.c4lbc3/rig/env.sh
export npm_config_prefix=$S/h/g
step() { local t0=$(date +%s); echo "== $(date -u +%H:%M:%S) START $*"; "$@"; local rc=$?; echo "== $(date -u +%H:%M:%S) END rc=$rc secs=$(( $(date +%s) - t0 )) :: $*"; return $rc; }
mkdir -p $S/tar $S/i $S/h/g
cd /data/tsw/checkout || exit 1
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && step npm pack --pack-destination $S/tar) || exit 1
done
cat > $S/i/package.json <<'JSON'
{
  "name": "eidnara-install",
  "private": true,
  "dependencies": {
    "@eidnara/cli": "file:/data/tsw/tmp/h352.c4lbc3/tar/eidnara-cli-0.1.0.tgz",
    "@eidnara/pi": "file:/data/tsw/tmp/h352.c4lbc3/tar/eidnara-pi-0.1.0.tgz",
    "@eidnara/opencode": "file:/data/tsw/tmp/h352.c4lbc3/tar/eidnara-opencode-0.1.0.tgz"
  },
  "overrides": {
    "@eidnara/shm-native": "file:/data/tsw/tmp/h352.c4lbc3/tar/eidnara-shm-native-0.1.0.tgz",
    "@eidnara/host-linux-x64-gnu": "file:/data/tsw/tmp/h352.c4lbc3/tar/eidnara-host-linux-x64-gnu-0.1.0.tgz"
  }
}
JSON
cd $S/i && step npm install --no-audit --no-fund || exit 1
step npm install -g --no-audit --no-fund @earendil-works/pi-coding-agent@1.12.0 || exit 1
ls $S/h/g/bin $S/i/node_modules/.bin
echo "== $(date -u +%H:%M:%S) ALL DONE"
