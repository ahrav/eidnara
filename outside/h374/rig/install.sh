#!/bin/bash
# The README's Install block behind the build (seat h374, after seat h352's): five tarballs and an install directory.
source /data/tsw/tmp/h374.zWOxLu/rig/env.sh
step() { local t0=$(date +%s); echo "== $(date -u +%H:%M:%S) START $*"; "$@"; local rc=$?; echo "== $(date -u +%H:%M:%S) END rc=$rc secs=$(( $(date +%s) - t0 )) :: $*"; return $rc; }
rm -rf $S/tar $S/i; mkdir -p $S/tar $S/i
cd /data/tsw/checkout || exit 1
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && step npm pack --pack-destination $S/tar) || exit 1
done
cat > $S/i/package.json <<'JSON'
{
  "name": "eidnara-install",
  "private": true,
  "dependencies": {
    "@eidnara/cli": "file:/data/tsw/tmp/h374.zWOxLu/tar/eidnara-cli-0.1.0.tgz",
    "@eidnara/pi": "file:/data/tsw/tmp/h374.zWOxLu/tar/eidnara-pi-0.1.0.tgz",
    "@eidnara/opencode": "file:/data/tsw/tmp/h374.zWOxLu/tar/eidnara-opencode-0.1.0.tgz"
  },
  "overrides": {
    "@eidnara/shm-native": "file:/data/tsw/tmp/h374.zWOxLu/tar/eidnara-shm-native-0.1.0.tgz",
    "@eidnara/host-linux-x64-gnu": "file:/data/tsw/tmp/h374.zWOxLu/tar/eidnara-host-linux-x64-gnu-0.1.0.tgz"
  }
}
JSON
cd $S/i && step npm install --no-audit --no-fund || exit 1
ls $S/i/node_modules/.bin
echo "== $(date -u +%H:%M:%S) ALL DONE"
