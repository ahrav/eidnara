#!/bin/bash
# Seat h317: the README's Install steps on the release tag, one after the other, as a person types them.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 9
step() { echo "== $(date -u +%T) $*"; "$@"; local s=$?; echo "== $(date -u +%T) status $s: $*"; [ $s -eq 0 ] || exit $s; }
git log --oneline -1
node --version; bun --version; cargo --version
step bun install --frozen-lockfile
step cargo build --release -p daemon --bin eidnara-host --locked
step bun run --cwd packages/shm-native build:native
step bun run build
step bun run inputs:fetch
step bun run payload:release
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs) || exit 8
done
ls -l dist-tarballs
echo "== $(date -u +%T) BUILD DONE"
