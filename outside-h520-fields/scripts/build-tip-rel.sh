#!/bin/bash
# Builds the tip's release binary and payload in the seat's one build tree, then puts the seat's branch back.
SCR=$(cat ~/research/outside/scratch-path.txt)
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
git checkout -q --detach e6ab7712a22bd1471de255ce474ede21fdfefe1c || exit 1
cargo build --release --locked -p daemon --bin eidnara-host; echo "tip bin exit $?"
bun scripts/build-host-payload.ts --release --out "$SCR/payload-tip-rel" --addon "$SCR/rel/unpacked/package/payload/native/shm_native.node" | tail -1
git checkout -q eid-outside/eid-1/outside-h520-fields || exit 1
cargo build --release --locked -p daemon --bin eidnara-host; echo "branch bin exit $?"
cargo build --release --locked -p host-runtime --example scope_probe; echo "branch example exit $?"
git status --short | wc -l
git log --oneline -1
echo "all done"
