#!/bin/bash
# Seat h319: the README's Install block on a clone moved to the tip b21f05bf5 (the same tree, built anew).
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin:$HOME/.cargo/bin
S=/data/tsw/tmp/h319.lLnvYC
set -x
cd $S || exit 9
if [ ! -d $S/rel/.git ]; then
  git clone -q --local /data/tsw/checkout $S/rel || exit 8
fi
cd $S/rel || exit 7
git fetch -q /data/tsw/checkout "+refs/remotes/origin/main:refs/remotes/origin/main" && git checkout -q --detach b21f05bf558642a77bf1a5bd2bcac7c3a56ed14a || exit 6
date -u +%T
bun install --frozen-lockfile || exit 11
date -u +%T
cargo build --release -p daemon --bin eidnara-host --locked || exit 12
date -u +%T
bun run --cwd packages/shm-native build:native || exit 13
date -u +%T
bun run build || exit 14
date -u +%T
bun run inputs:fetch || exit 15
date -u +%T
bun run payload:release || exit 16
date -u +%T
mkdir -p $S/tarballs2
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination $S/tarballs2) || exit 17
done
date -u +%T
echo BUILD-DONE
