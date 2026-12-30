#!/usr/bin/env bash
# Builds the tip of the default branch as it stood at 05:15 UTC, installs it by README, and puts the checkout back on the newest release's tree.
set -uo pipefail
export PATH=/opt/node/line-24/bin:$PATH
S=$(cat ~/research/outside/scratch-path)
~/research/outside/build.sh b21f05bf5 "$S/tarballs-tip"
status=$?
cd /data/tsw/checkout && git checkout --detach eidnara-2026.12.29 && bun install --frozen-lockfile && bun run build
mkdir -p "$S/insttip" && cd "$S/insttip" && sed "s#tarballs-29#tarballs-tip#g" "$S/inst29/package.json" > package.json && npm install
sha256sum "$S/insttip/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json"
echo "BUILD3-DONE $status"
