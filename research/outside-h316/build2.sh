#!/usr/bin/env bash
# Builds the earlier release, then puts the checkout back on the newest release's tree.
set -uo pipefail
S=$(cat ~/research/outside/scratch-path)
~/research/outside/build.sh eidnara-2026.12.28.4 "$S/tarballs-284"
status=$?
cd /data/tsw/checkout && git checkout --detach eidnara-2026.12.29 && PATH=/opt/node/line-24/bin:$PATH bun install --frozen-lockfile && PATH=/opt/node/line-24/bin:$PATH bun run build
echo "BUILD2-DONE $status"
