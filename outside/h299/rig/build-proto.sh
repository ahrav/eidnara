#!/bin/bash
# Seat h299: the prototype on the seat's branch, built by the README's Install block in the same checkout and installed
# beside the tip's install: tarballs in <S>/tar-proto, install in <S>/i-proto. The tip's tarballs in <S>/tar stay.
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
S=/data/tsw/tmp/h299.VbNU
cd /data/tsw/checkout || exit 9
step() { local t0=$(date +%s); echo "== $(date -u +%T) $*"; "$@"; local rc=$?; echo "== $(date -u +%T) rc=$rc secs=$(( $(date +%s) - t0 )) :: $*"; return $rc; }
git rev-parse HEAD; git status --short | head -20
step bun run --cwd packages/opencode-plugin typecheck || exit 1
step bun run --cwd packages/pi-plugin typecheck || exit 1
step cargo build --release -p daemon --bin eidnara-host --locked || exit 2
step bun run build || exit 4
step bun run payload:release || exit 6
rm -rf "$S/tar-proto" && mkdir -p "$S/tar-proto"
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && step npm pack --pack-destination "$S/tar-proto") || exit 7
done
rm -rf "$S/i-proto" && mkdir -p "$S/i-proto" && sed "s#$S/tar/#$S/tar-proto/#g" "$S/i/package.json" > "$S/i-proto/package.json"
(cd "$S/i-proto" && step env -i HOME=$S/h PATH=/opt/node/line-24/bin:/usr/bin:/bin npm install) || exit 8
sha256sum "$S/i/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json" "$S/i-proto/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json"
echo "PROTO-BUILD-DONE $(date -u +%T)"
