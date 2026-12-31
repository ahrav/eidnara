#!/bin/bash
# The typed walk's listing cells of seat h399: run-walk.sh <label>.
S=/data/tsw/tmp/h399.KoT2bN
cd /data/tsw/checkout/packages/e2e-tests || exit 1
{ time env PATH=/opt/node/line-24/bin:$PATH TMPDIR="$S/w" TYPED_WALK_CELLS=listing bun scripts/typed-walk.ts; } > "$S/typed-walk-listing-$1.log" 2>&1
echo "exit=$?" >> "$S/typed-walk-listing-$1.log"
cp "$S/typed-walk-listing-$1.log" "$HOME/research/outside/h399/"
