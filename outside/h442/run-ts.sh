#!/bin/bash
# Outside seat h442: one planted defect against the TypeScript checks that the README's
# "Development" names through `bun run check:repo`, for the two plugin packages.
# usage: run-ts.sh <defect-name>   (the patch is work/defects/<defect-name>.patch)
# Writes logs/<defect>/<step>.log and appends one line a step to work/results.tsv.
S=$(cat ~/research/outside/h442-scratch-path.txt)
export PATH=/opt/node/line-24/bin:$PATH
D="$1"
R=/data/tsw/checkout
L="$S/logs/$D"
mkdir -p "$L"
cd "$R" || exit 2
git apply --check "$S/work/defects/$D.patch" || { echo "patch does not apply" >&2; exit 2; }
git apply "$S/work/defects/$D.patch"
step() { # step <name> <dir> <command...>
    local name="$1" dir="$2"; shift 2
    local t0=$(date +%s.%N)
    (cd "$dir" && "$@") > "$L/$name.log" 2>&1
    local code=$?
    local t1=$(date +%s.%N)
    local secs=$(echo "$t1 - $t0" | bc)
    local fails=$(grep -c '^(fail)' "$L/$name.log")
    printf '%s\t%s\t%s\t%.1f\t%s\n' "$D" "$name" "$code" "$secs" "$fails" >> "$S/work/results.tsv"
}
step oc-typecheck packages/opencode-plugin bun run typecheck
step pi-typecheck packages/pi-plugin bun run typecheck
step oc-lint packages/opencode-plugin bun run lint
step pi-lint packages/pi-plugin bun run lint
step oc-test packages/opencode-plugin bun run test &
step pi-test packages/pi-plugin bun run test &
wait
git apply -R "$S/work/defects/$D.patch"
git status --short | head -5
echo "done $D" > "$L/done"
