#!/bin/bash
# The README's Install block, second half, less `bun run inputs:fetch`: the eight locked inputs stand in target/host-inputs,
# taken from the host tarball of the release eidnara-2026.12.29 and checked by the lock's sums.
export PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
cd /data/tsw/tmp/h498.fuS1du/src || exit 9
set -x
date -u
bun run payload:release || exit 5
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs) || exit 6
done
ls -la dist-tarballs
date -u
echo BUILD2-DONE
