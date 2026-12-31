#!/bin/bash
# install.sh: the README's Install block behind its build steps: five tarballs and an install directory of the seat's
# own (seat h407). The tarballs go to the scratch directory, not to the checkout.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h407.idhBxC
cd /data/tsw/checkout || exit 1
mkdir -p $S/dist-tarballs $S/i
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination $S/dist-tarballs) || exit 1
done
T=$S/dist-tarballs
cat > $S/i/package.json <<JSON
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
cd $S/i && env HOME=$S/home npm install && echo installed
