#!/bin/sh
# The outside seat h333's run of the arm `eidnara` on the harbor day with one more file in each project of the workflow:
# the project's own `.eidnara/eidnara.jsonc`. No hook is set, so the arm's file and the daemon's are the driver's own:
# this is what a person can turn for a comparison by the documents alone.
#   project-day.sh <scratch> <run's name, 19 bytes> <opencode|pi> <the project file's JSON> [<the file's path in the project> [<tools to leave out of the inputs>]]
# The path is `.eidnara/eidnara.jsonc` where none is given; `opencode.jsonc` is OpenCode's own file, whose `tools` the
# README names as the switch for a tool of Eidnara's.
set -u
S=$1; NAME=$2; HARNESS=$3; FILE=$4; AT=${5:-.eidnara/eidnara.jsonc}; WITHOUT=${6:-}
REPO=$(cd "$(dirname "$0")/../.." && pwd)
KIT=$REPO/outside/h333-ergonomics
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$S/tmp/$NAME" "$S/logs" "$S/r" "$S/days/$NAME"
DAY=$KIT/harbor-day
if [ -n "$WITHOUT" ]; then
    DAY=$S/days/$NAME/inputs
    (cd "$REPO" && H333_WITHOUT_TOOLS=$WITHOUT bun "$KIT/make-day.ts" "$DAY" > /dev/null) || exit 3
fi
H333_FILE=$FILE H333_AT=$AT bun -e '
const fs = require("fs");
const w = JSON.parse(fs.readFileSync(process.argv[1], "utf8"));
for (const age of ["fresh", "aged"]) w.projects[age].files[process.env.H333_AT] = process.env.H333_FILE + "\n";
fs.writeFileSync(process.argv[2], JSON.stringify(w));
' "$KIT/harbor-day/workflow.json" "$S/days/$NAME/workflow.json" || exit 3
START=$(date -u +%s)
cd "$REPO/packages/e2e-tests" || exit 3
TMPDIR=$S/tmp/$NAME H333_CHECKOUT=$REPO H333_TRUTH=$KIT/harbor-day/truth.json \
    H333_RUNNER=$REPO/target/debug/examples/eval_runner H333_NO_BUILD=1 H333_NO_ISOLATION=1 \
    timeout 240 bun "$KIT/compare-scripted.ts" --harnesses "harnesses/$HARNESS.json" --workflow "$S/days/$NAME/workflow.json" \
    --inputs "$DAY/inputs-$HARNESS.json" --labels "$KIT/harbor-day/labels.json" --means eidnara --out "$S/r/$NAME" \
    > "$S/logs/$NAME.log" 2>&1
STATUS=$?
echo "status $STATUS seconds $(($(date -u +%s) - START)) project file $AT $FILE without $WITHOUT" >> "$S/logs/$NAME.log"
rm -rf "$S/r/$NAME/arms" "$S/tmp/$NAME"
