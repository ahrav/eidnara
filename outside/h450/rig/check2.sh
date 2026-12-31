#!/bin/bash
# The repository's TypeScript gate (ci.yml, step "TypeScript") and the plugin's bundle smokes on the prototype commit, in a
# clone whose path holds no letters of the logger test's made-up secret (the first clone's path, h450.uJaZqH, holds "Zq").
export PATH=/opt/node/line-24/bin:$PATH
export HOME=/data/tsw/tmp/h450c.SRZX3o/home
export TMPDIR=/data/tsw/tmp/h450c.SRZX3o/t
mkdir -p /data/tsw/tmp/h450c.SRZX3o/home /data/tsw/tmp/h450c.SRZX3o/t
cd /data/tsw/tmp/h450c.SRZX3o/tip || exit 1
date -u
git log --oneline -1
bun install --frozen-lockfile 2>&1 | tail -2
scripts/forbid-tool-literals.sh; echo "tool-literals exit $?"
bun run check:repo; echo "check:repo exit $?"
bun run --cwd packages/opencode-plugin smoke; echo "plugin smoke exit $?"
date -u
echo CHECK-DONE
