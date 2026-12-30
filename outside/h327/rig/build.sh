#!/bin/bash
# build.sh <name> <commit>: the README's Install block in the one build tree, tarballs to tar-<name>.
S=/data/tsw/tmp/h327.plUT
name=$1; commit=$2
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
cd $S/src || exit 9
set -e
git checkout -q -f "$commit"
git clean -q -fdx -e target -e node_modules
date -u +"%T start $name $(git rev-parse --short HEAD)"
bun install --frozen-lockfile 2>&1 | tail -2
cargo build --release -p daemon --bin eidnara-host --locked 2>&1 | tail -3
date -u +"%T cargo done"
bun run --cwd packages/shm-native build:native 2>&1 | tail -2
bun run build 2>&1 | tail -3
bun run inputs:fetch 2>&1 | tail -3
bun run payload:release 2>&1 | tail -3
rm -rf $S/tar-$name; mkdir -p $S/tar-$name
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination $S/tar-$name 2>&1 | tail -1)
done
ls -la $S/tar-$name
date -u +"%T BUILD-DONE $name"
