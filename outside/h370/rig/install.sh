#!/usr/bin/env bash
# The README's Install block behind the build: five tarballs, the install directory, and Pi 1.12.0 (seat h370, after seats h339 and h342).
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h370.YO45xI
cd /data/tsw/checkout || exit 1
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination "$S/tarballs") || { echo "pack $package failed"; echo failed > $S/install.done; exit 1; }
done
cat > $S/i/package.json <<JSON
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
(cd $S/i && npm install) || { echo "npm install failed"; echo failed > $S/install.done; exit 1; }
npm install -g --prefix $S/g @earendil-works/pi-coding-agent@1.12.0 || { echo "pi install failed"; echo failed > $S/install.done; exit 1; }
echo ok > $S/install.done
