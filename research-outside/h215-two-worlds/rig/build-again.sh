#!/bin/bash
# Seat h215: the tip's packages once more (the first scratch was removed), then the prototype's OpenCode plugin.
export PATH=/opt/node/line-24/bin:$PATH
set -ex
cd /data/tsw/checkout
cargo build --release -p daemon --bin eidnara-host --locked
bun run build
bun run payload:release
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do (cd "packages/$package" && npm pack --pack-destination /data/tsw/tmp/h215b.Sg59lB/tarballs-tip); done
git checkout -q --detach origin/eid-outside/eid-1/outside-h215-system
bun run --cwd packages/opencode-plugin build
(cd packages/opencode-plugin && npm pack --pack-destination /data/tsw/tmp/h215b.Sg59lB/tarballs-proto)
ls -la /data/tsw/tmp/h215b.Sg59lB/tarballs-tip /data/tsw/tmp/h215b.Sg59lB/tarballs-proto
echo BUILD-AGAIN-DONE
