#!/bin/bash
# The typed walk's listing cells and the sixteen kinds once more at the branch's commit b4a65ecc84.
S=/data/tsw/tmp/h399.KoT2bN
cd /data/tsw/checkout/packages/e2e-tests && PATH=/opt/node/line-24/bin:$PATH TMPDIR="$S/w" TYPED_WALK_CELLS=listing bun scripts/typed-walk.ts > "$S/typed-walk-listing-5.log" 2>&1
echo "exit=$?" >> "$S/typed-walk-listing-5.log"
cp "$S/typed-walk-listing-5.log" "$HOME/research/outside/h399/"
"$S/run-one.sh" head-kinds a_resumed_task_beside_a_clean_run_of_itself
echo chain-done > "$S/chain4.done"
