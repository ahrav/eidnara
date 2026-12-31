#!/bin/bash
# The typed walk's listing cells with the mark's lines (seat h447): run-walk.sh <label>
S=/data/tsw/tmp/h447.HNCTOo
cd /data/tsw/checkout/packages/e2e-tests || exit 1
{ time env PATH=/opt/node/line-24/bin:$PATH TMPDIR="$S/w" TYPED_WALK_CELLS=listing bun scripts/typed-walk.ts; } > "$S/walk-$1.log" 2>&1
echo "exit=$?" >> "$S/walk-$1.log"
cp "$S/walk-$1.log" "$HOME/research/outside/h447/walk-$1.log"
