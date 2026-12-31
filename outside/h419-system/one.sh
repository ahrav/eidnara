#!/bin/sh
# The outside seat h419's start of one run under a name:
#   one.sh <scratch> <name> <arguments of run.ts ...>
# `H419_OVERLAY` and `H419_NO_CAPTURE_WAIT` pass through to the seat's hooks. The run's temporary files stand in a
# directory of its own under the scratch directory, and its arms' directories are removed at its end.
set -u
S=$1; NAME=$2; shift 2
REPO=$(cd "$(dirname "$0")/../.." && pwd)
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$S/t/$NAME" "$S/logs" "$S/r"
START=$(date -u +%s)
cd "$REPO" || exit 3
TMPDIR=$S/t/$NAME timeout "${H419_TIMEOUT:-1500}" bun outside/h419-system/run.ts --out "$S/r/$NAME" "$@" \
    > "$S/logs/$NAME.log" 2>&1
STATUS=$?
echo "status $STATUS seconds $(($(date -u +%s) - START)) args $* overlay ${H419_OVERLAY:-}" >> "$S/logs/$NAME.log"
rm -rf "$S/r/$NAME/arms" "$S/t/$NAME"
exit $STATUS
