#!/bin/bash
# Seat h270: the head of the open change's branch eid/eid-1/2262-late-statement-kept-for-search, built by the README's
# Install block in a clone of its own and installed in <S>/i3, for one cell of the round.
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
S=/data/tsw/tmp/h270.MAVagl
cd "$S/src3" || exit 9
step() { local t0=$(date +%s); echo "== $(date -u +%T) $*"; "$@"; local rc=$?; echo "== $(date -u +%T) rc=$rc secs=$(( $(date +%s) - t0 )) :: $*"; return $rc; }
step bun install --frozen-lockfile || exit 1
step cargo build --release -p daemon --bin eidnara-host --locked || exit 2
step bun run --cwd packages/shm-native build:native || exit 3
step bun run build || exit 4
step bun run inputs:fetch || exit 5
step bun run payload:release || exit 6
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && step npm pack --pack-destination ../../dist-tarballs) || exit 7
done
mkdir -p "$S/i3" && cd "$S/i3" || exit 8
sed "s#$S/src/dist-tarballs/#$S/src3/dist-tarballs/#g" "$S/i/package.json" > package.json
step npm install || exit 9
sha256sum "$S/i3/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json"
echo "BUILD3-DONE $(date -u +%T)"
