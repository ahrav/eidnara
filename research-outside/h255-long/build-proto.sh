#!/bin/bash
# The README's Install steps for the prototype's worktree (seat h255); tarballs and install stand beside the tip's.
export PATH=/opt/node/line-24/bin:$PATH
set -ex
S=/data/tsw/tmp/h255.7hgr0P
X=${1:-p}
cd $S/wt
rm -rf target; ln -s $S/target-rel target
bun install --frozen-lockfile
CARGO_TARGET_DIR=$S/target-rel cargo build -p daemon --bin eidnara-host --release --locked
CARGO_TARGET_DIR=$S/target-rel cargo build --release -p shm-native --locked && cp -f $S/target-rel/release/libshm_native.so packages/shm-native/shm_native.node
bun run build
mkdir -p $S/target-rel/host-inputs
cp -rn /data/tsw/checkout/target/host-inputs/. $S/target-rel/host-inputs/
bun run inputs:fetch
bun run payload:release
rm -rf $S/tarballs-$X $S/inst-$X; mkdir -p $S/tarballs-$X $S/inst-$X
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination $S/tarballs-$X >/dev/null)
done
sed "s|/tarballs/|/tarballs-$X/|g" $S/inst/package.json > $S/inst-$X/package.json
. /home/tsw/research/outside/rig/env.sh
cd $S/inst-$X && npm install --no-audit --no-fund 2>&1 | tail -3
ls $S/inst-$X/node_modules/@eidnara
echo BUILD-PROTO-DONE
