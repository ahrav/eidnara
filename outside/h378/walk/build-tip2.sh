#!/bin/bash
# Seat h378: the README's build and install at the default branch's tip of 23:51 UTC (f33db02f65), into a third pair of directories.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 9
step() { echo "=== $(date -u +%H:%M:%S) $*"; }
git checkout -q --detach f33db02f65648f12846cb86cc0eedf018649dc23 || exit 1
step "bun install"; bun install --frozen-lockfile || exit 1
step "cargo build"; cargo build --release -p daemon --bin eidnara-host --locked || exit 2
step "shm-native"; bun run --cwd packages/shm-native build:native || exit 3
step "bun run build"; bun run build || exit 4
step "inputs:fetch"; bun run inputs:fetch || exit 5
step "payload:release"; bun run payload:release || exit 6
step "pack"; mkdir -p /data/tsw/tmp/h378.Y28aEd/dist-tarballs-tip2
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination /data/tsw/tmp/h378.Y28aEd/dist-tarballs-tip2) || exit 7
done
step "install"; mkdir -p /data/tsw/tmp/h378.Y28aEd/install-tip2 && cd /data/tsw/tmp/h378.Y28aEd/install-tip2 || exit 8
sed 's|/dist-tarballs/|/dist-tarballs-tip2/|g' /data/tsw/tmp/h378.Y28aEd/install/package.json > package.json
npm install || exit 8
sha256sum node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json
cd /data/tsw/checkout && git rev-parse HEAD
step "done"; echo BUILD_OK
