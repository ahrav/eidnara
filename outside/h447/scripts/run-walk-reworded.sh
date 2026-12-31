#!/bin/bash
# The typed walk's four cells of a correction in other words (seat h447): run-walk-reworded.sh <label>
S=/data/tsw/tmp/h447.HNCTOo
cd /data/tsw/checkout || exit 1
cargo build -p daemon --bin eidnara-host --locked > "$S/reworded-build.log" 2>&1
cargo build --locked -p portable-conformance --example resumed_task >> "$S/reworded-build.log" 2>&1
cd packages/e2e-tests || exit 1
{ time env PATH=/opt/node/line-24/bin:$PATH TMPDIR="$S/w" TYPED_WALK_CELLS=reworded bun scripts/typed-walk.ts; } > "$S/walk-reworded-$1.log" 2>&1
echo "exit=$?" >> "$S/walk-reworded-$1.log"
cp "$S/walk-reworded-$1.log" "$HOME/research/outside/h447/walk-reworded-$1.log"
