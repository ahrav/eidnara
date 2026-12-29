#!/bin/bash
# The README's install steps for the payload of the release worktree, with the fetched inputs of the checkout.
. /home/tsw/research/outside/h260/roads/env.sh
set -ex
cd $R/rel
node --version; bun --version
bun install --frozen-lockfile
CARGO_TARGET_DIR=$R/rel-target cargo build --release -p shm-native --locked
cp -f $R/rel-target/release/libshm_native.so packages/shm-native/shm_native.node
bun run build
bun scripts/build-host-payload.ts --release --out $R/relp --launcher $R/rel-target/release/eidnara-host --inputs-dir /data/tsw/checkout/target/host-inputs
ls -la $R/relp
echo REL-PAYLOAD-DONE
