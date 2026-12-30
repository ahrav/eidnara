#!/bin/bash
# The README's Install block behind a build of the default branch's tip, into a second install directory (seat h374):
# five tarballs under tar2/ and the install under i2/, beside the first build's install, which a running daemon uses.
source /data/tsw/tmp/h374.zWOxLu/rig/env.sh
step() { local t0=$(date +%s); echo "== $(date -u +%H:%M:%S) START $*"; "$@"; local rc=$?; echo "== $(date -u +%H:%M:%S) END rc=$rc secs=$(( $(date +%s) - t0 )) :: $*"; return $rc; }
rm -rf $S/tar2 $S/i2; mkdir -p $S/tar2 $S/i2
cd /data/tsw/checkout || exit 1
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && step npm pack --pack-destination $S/tar2) || exit 1
done
cat > $S/i2/package.json <<'JSON'
{
  "name": "eidnara-install",
  "private": true,
  "dependencies": {
    "@eidnara/cli": "file:/data/tsw/tmp/h374.zWOxLu/tar2/eidnara-cli-0.1.0.tgz",
    "@eidnara/pi": "file:/data/tsw/tmp/h374.zWOxLu/tar2/eidnara-pi-0.1.0.tgz",
    "@eidnara/opencode": "file:/data/tsw/tmp/h374.zWOxLu/tar2/eidnara-opencode-0.1.0.tgz"
  },
  "overrides": {
    "@eidnara/shm-native": "file:/data/tsw/tmp/h374.zWOxLu/tar2/eidnara-shm-native-0.1.0.tgz",
    "@eidnara/host-linux-x64-gnu": "file:/data/tsw/tmp/h374.zWOxLu/tar2/eidnara-host-linux-x64-gnu-0.1.0.tgz"
  }
}
JSON
cd $S/i2 && step npm install --no-audit --no-fund || exit 1
echo "== $(date -u +%H:%M:%S) ALL DONE"
