#!/bin/bash
# Seat h279: the README's Install block on a clone of the tip, as seats h229 and h252 did it.
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin:$HOME/.cargo/bin
S=/data/tsw/tmp/h331.mE2Fqf
set -x
cd $S || exit 9
if [ ! -d $S/tip/.git ]; then
  git clone -q --local /data/tsw/checkout $S/tip || exit 8
fi
cd $S/tip || exit 7
git checkout -q --detach e35d9790bf180de42d7945097c2d78759d98acc8 || exit 6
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
mkdir -p $S/tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination $S/tarballs) || exit 17
done
date -u +%T
echo BUILD-DONE
