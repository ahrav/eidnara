#!/bin/sh
# The outside seat h333's run of the documented command over a workflow whose project carries its own Eidnara file
# (`.eidnara/eidnara.jsonc`): no hook is set, so the arm is the driver's own. The isolation target and the bundles'
# build are left out, since they are behind the arms.
#   project-file.sh <scratch> <capture|fold|memory> <run's name>
set -u
S=$1; WHICH=$2; NAME=$3
REPO=$(cd "$(dirname "$0")/../.." && pwd)
KIT=$REPO/outside/h333-ergonomics
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$S/tmp/$NAME" "$S/logs" "$S/r"
START=$(date -u +%s)
cd "$REPO/packages/e2e-tests" || exit 3
TMPDIR=$S/tmp/$NAME H333_CHECKOUT=$REPO H333_TRUTH=$KIT/tide-gauge/truth.json \
    H333_RUNNER=$REPO/target/debug/examples/eval_runner H333_NO_BUILD=1 H333_NO_ISOLATION=1 \
    bun "$KIT/compare-scripted.ts" --harnesses harnesses/opencode.json --workflow "$KIT/project-file/$WHICH/workflow.json" \
    --inputs "$KIT/tide-gauge/inputs.json" --labels "$KIT/tide-gauge/labels.json" --means eidnara --out "$S/r/$NAME" \
    > "$S/logs/$NAME.log" 2>&1
STATUS=$?
echo "status $STATUS seconds $(($(date -u +%s) - START))" >> "$S/logs/$NAME.log"
rm -rf "$S/r/$NAME/arms" "$S/tmp/$NAME"
