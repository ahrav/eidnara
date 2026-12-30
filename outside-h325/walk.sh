#!/bin/bash
# The host's own walk on the scripted provider: walk.sh <record.json>; H325_ROOT as in run.sh.
S=${H325_ROOT:?the scratch root}
cd "$S/host/suite" &&
PATH=/opt/node/line-24/bin:$PATH H325_SCRATCH=$S/dr \
H325_WALK=$(printf 'bun\nrun\n%s\n%s' "$S/host/src/walk.ts" "$1") \
CARGO_TARGET_DIR=$S/target cargo test --test joint walk_on_scripted -- --nocapture
