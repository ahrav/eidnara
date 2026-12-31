#!/usr/bin/env bash
# Outside seat h452: states of kit.ts with OpenCode 1.19.6 and all four means on the release direct_host_fixture.
# Usage: oc.sh <work that kit.ts filled> <short scratch dir> <results dir> <state>...
# An arm with Eidnara has room for an `--out` of 56 bytes, so each state runs in <short scratch dir>/<its first 3 letters>.
set -uo pipefail
WORK="$(realpath "$1")"; SHORT="$2"; RES="$3"; shift 3; mkdir -p "$RES" "$SHORT"; RES="$(realpath "$RES")"; SHORT="$(realpath "$SHORT")"
HERE="$(cd "$(dirname "$0")" && pwd)"
export PATH=/opt/node/line-24/bin:$PATH
cd "$HERE/../packages/e2e-tests" || exit 1
for name in "$@"; do
    dir="$SHORT/${name:0:3}"; out="$RES/$name"; rm -rf "$out" "$dir"; mkdir -p "$out" "$dir"
    cp "$WORK/$name"/{workflow,labels,truth}.json "$WORK/$name/what.txt" "$dir/"
    cp "$dir"/{workflow,labels,truth}.json "$dir/what.txt" "$out/"
    H452_HARNESS=opencode bun ../../outside-h452/run.ts "$dir" > "$out/run.log" 2>&1; echo "status $?" >> "$out/run.log"
    [ -d "$dir/out/records" ] && cp -r "$dir/out/records" "$out/records"
    for file in scores.json work.json report/report.md; do [ -f "$dir/out/$file" ] && cp "$dir/out/$file" "$out/"; done
    rm -rf "$dir"
done
echo "oc.sh: done" > "$RES/done"
