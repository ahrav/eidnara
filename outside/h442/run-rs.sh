#!/bin/bash
# Outside seat h442: one planted defect against `cargo test --locked -p daemon`, the README's
# "Development" command for the daemon. Build jobs are capped and the run is niced so that a
# TypeScript run beside it keeps its processors; the tests' own threads are cargo's default.
# usage: run-rs.sh <defect-name> [extra cargo test arguments]
S=$(cat ~/research/outside/h442-scratch-path.txt)
D="$1"; shift
R=/data/tsw/checkout
L="$S/logs/$D"
mkdir -p "$L"
cd "$R" || exit 2
if [ "$D" != baseline ]; then
    git apply --check "$S/work/defects/$D.patch" || { echo "patch does not apply" >&2; exit 2; }
    git apply "$S/work/defects/$D.patch"
fi
t0=$(date +%s.%N)
nice -n 10 cargo test --locked -p daemon -j 64 "$@" > "$L/cargo-test.log" 2>&1
code=$?
t1=$(date +%s.%N)
secs=$(echo "$t1 - $t0" | bc)
fails=$(grep -c '^test .* FAILED$' "$L/cargo-test.log")
printf '%s\t%s\t%s\t%.1f\t%s\n' "$D" "cargo-test-daemon" "$code" "$secs" "$fails" >> "$S/work/results.tsv"
if [ "$D" != baseline ]; then git apply -R "$S/work/defects/$D.patch"; fi
git status --short | head -5
echo "done $D" > "$L/done"
