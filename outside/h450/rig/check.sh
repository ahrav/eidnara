#!/bin/bash
# The repository's TypeScript gate (ci.yml, step "TypeScript") on the prototype commit, with the worker's Node of line 24 first on PATH.
export PATH=/opt/node/line-24/bin:$PATH
export HOME=/data/tsw/tmp/h450.uJaZqH/nh
export TMPDIR=/data/tsw/tmp/h450.uJaZqH/t
cd /data/tsw/tmp/h450.uJaZqH/tip || exit 1
date -u
scripts/forbid-tool-literals.sh; echo "tool-literals exit $?"
bun run check:repo; echo "check:repo exit $?"
bun run --cwd packages/opencode-plugin smoke; echo "plugin smoke exit $?"
date -u
echo CHECK-DONE
