#!/usr/bin/env bash
# The README's Install block behind the build, at the head of the open branch eid/eid-1/2304-workspace-import
# (960b51ea0, the worktree $S/wt2304): five tarballs and an install directory of their own (seat h370). Pi 1.12.0 is
# the one that rig/install.sh installed.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h370.YO45xI
cd $S/wt2304 || exit 1
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination "$S/tarballs2") || { echo "pack $package failed"; echo failed > $S/install2.done; exit 1; }
done
cat > $S/i2/package.json <<JSON
{
  "name": "eidnara-install",
  "private": true,
  "dependencies": {
    "@eidnara/cli": "file:$S/tarballs2/eidnara-cli-0.1.0.tgz",
    "@eidnara/pi": "file:$S/tarballs2/eidnara-pi-0.1.0.tgz",
    "@eidnara/opencode": "file:$S/tarballs2/eidnara-opencode-0.1.0.tgz"
  },
  "overrides": {
    "@eidnara/shm-native": "file:$S/tarballs2/eidnara-shm-native-0.1.0.tgz",
    "@eidnara/host-linux-x64-gnu": "file:$S/tarballs2/eidnara-host-linux-x64-gnu-0.1.0.tgz"
  }
}
JSON
(cd $S/i2 && npm install) || { echo "npm install failed"; echo failed > $S/install2.done; exit 1; }
echo ok > $S/install2.done
