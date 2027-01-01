#!/bin/bash
# The README's Install block, first half (up to `bun run build`), at the tip, in the seat's one build tree.
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
cd /data/tsw/tmp/h498.fuS1du/src || exit 9
set -x
date -u
bun install --frozen-lockfile || exit 1
cargo build --release -p daemon --bin eidnara-host --locked || exit 2
bun run --cwd packages/shm-native build:native || exit 3
bun run build || exit 4
date -u
echo BUILD1-DONE
