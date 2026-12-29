#!/bin/bash
# Seat h270: the prototype's build in the scratch clone, packed beside the tip's tarballs and installed in a directory of its own.
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
S=/data/tsw/tmp/h270.MAVagl
cd "$S/src" || exit 9
step() { local t0=$(date +%s); echo "== $(date -u +%T) $*"; "$@"; local rc=$?; echo "== $(date -u +%T) rc=$rc secs=$(( $(date +%s) - t0 )) :: $*"; return $rc; }
step cargo build -j 64 --release -p daemon --bin eidnara-host --locked || exit 2
step bun run payload:release || exit 6
mkdir -p dist-tarballs-proto
cp dist-tarballs/eidnara-cli-0.1.0.tgz dist-tarballs/eidnara-pi-0.1.0.tgz dist-tarballs/eidnara-opencode-0.1.0.tgz dist-tarballs/eidnara-shm-native-0.1.0.tgz dist-tarballs-proto/
(cd packages/host-linux-x64-gnu && step npm pack --pack-destination ../../dist-tarballs-proto) || exit 7
mkdir -p "$S/i2" && cd "$S/i2" || exit 8
sed "s#$S/src/dist-tarballs/#$S/src/dist-tarballs-proto/#g" "$S/i/package.json" > package.json
step npm install || exit 9
sha256sum "$S/i/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json" "$S/i2/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json"
echo "PROTO-BUILD-DONE $(date -u +%T)"
