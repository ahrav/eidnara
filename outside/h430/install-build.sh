#!/bin/bash
# Outside seat h430: the README's Install block, as written, in the checkout at the default branch's tip, up to the
# native payload (no tarballs): the build that a second host hands to `BuildProvider::new`.
here=$(cd "$(dirname "$0")" && pwd)
checkout=$(cd "$here/../.." && pwd)
export PATH=/opt/node/line-24/bin:$PATH
cd "$checkout" || exit 1
set -x
date -u +%H:%M:%S
bun install --frozen-lockfile || exit 11
date -u +%H:%M:%S
cargo build --release -p daemon --bin eidnara-host --locked || exit 12
date -u +%H:%M:%S
bun run --cwd packages/shm-native build:native || exit 13
date -u +%H:%M:%S
bun run build || exit 14
date -u +%H:%M:%S
bun run inputs:fetch || exit 15
date -u +%H:%M:%S
bun run payload:release || exit 16
date -u +%H:%M:%S
echo INSTALL-BUILD-DONE
