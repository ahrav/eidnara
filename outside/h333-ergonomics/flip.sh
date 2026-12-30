#!/bin/sh
# The outside seat h333's one run of one arm under one turned default: `eval:compare --means eidnara` on the harbor
# day, through the wrapper, with no bundle build and no isolation target behind it.
#   flip.sh <scratch> <name> <opencode|pi> <what is laid over the arm's file, as JSON> [<tools to leave out of the inputs> [<1: no turn waits for the capture queue>]]
# It leaves <scratch>/r/<name>, a name of at most 19 bytes here, since the command gives `--out` 47, with the records,
# the scores, the report and `kept/`, and removes the arms' directories. The JSON goes to the command as the file of
# `--configuration`, the flag of this branch's prototype; `{}` runs the arm under the driver's own file.
set -u
S=$1; NAME=$2; HARNESS=$3; OVER=$4; WITHOUT=${5:-}; NOWAIT=${6:-}
REPO=$(cd "$(dirname "$0")/../.." && pwd)
KIT=$REPO/outside/h333-ergonomics
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$S/tmp/$NAME" "$S/logs" "$S/r" "$S/days"
DAY=$KIT/harbor-day
if [ -n "$WITHOUT" ]; then
    DAY=$S/days/$NAME
    (cd "$REPO" && H333_WITHOUT_TOOLS=$WITHOUT bun "$KIT/make-day.ts" "$DAY" > /dev/null) || exit 3
fi
OUT=$S/r/$NAME
[ -f "$OUT/report/report.md" ] && exit 0
# A try that left no report gives way to the next one, and its log is kept under another name.
rm -rf "$OUT"
[ -f "$S/logs/$NAME.log" ] && mv "$S/logs/$NAME.log" "$S/logs/$NAME.try-$(date -u +%H%M%S).log"
printf '%s\n' "$OVER" > "$S/days/$NAME.configuration.json"
START=$(date -u +%s)
cd "$REPO/packages/e2e-tests" || exit 3
TMPDIR=$S/tmp/$NAME H333_CHECKOUT=$REPO H333_TRUTH=$DAY/truth.json \
    H333_RUNNER=$REPO/target/debug/examples/eval_runner H333_NO_BUILD=1 H333_NO_ISOLATION=1 \
    H333_NO_CAPTURE_WAIT=$NOWAIT \
    bun "$KIT/compare-scripted.ts" --harnesses "harnesses/$HARNESS.json" --workflow "$DAY/workflow.json" \
    --inputs "$DAY/inputs-$HARNESS.json" --labels "$DAY/labels.json" --means "${H333_MEANS:-eidnara}" \
    --configuration "$S/days/$NAME.configuration.json" --out "$OUT" \
    > "$S/logs/$NAME.log" 2>&1
STATUS=$?
END=$(date -u +%s)
echo "status $STATUS seconds $((END - START)) configuration $OVER without $WITHOUT nowait $NOWAIT" >> "$S/logs/$NAME.log"
if [ -d "$OUT/arms" ]; then
    mkdir -p "$OUT/kept"
    for arm in "$OUT"/arms/*/; do
        a=$(basename "$arm")
        find "$arm" -name 'eidnara.jsonc' -size -64k 2>/dev/null | while read -r f; do
            cp "$f" "$OUT/kept/$a.$(echo "${f#"$arm"}" | tr '/' '_')"
        done
        [ -f "$arm/eidnara.log" ] && tail -c 200000 "$arm/eidnara.log" > "$OUT/kept/$a.eidnara.log.tail"
    done
    [ -n "${H333_KEEP_ARMS:-}" ] || rm -rf "$OUT/arms"
fi
rm -rf "$S/tmp/$NAME"
exit $STATUS
