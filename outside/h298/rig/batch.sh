#!/bin/bash
# Seat h298 rig: a batch of cells. batch.sh <pi|oc> <scratch> <outdir> <parallel> <cells file>
# A line of the cells file: <tag> <arm L|U> [step...]. Each cell runs under a directory of its own, which is removed behind it.
set -u
harness=$1; scratch=$2; out=$3; parallel=$4; cells=$5
export PATH=/opt/node/line-24/bin:$PATH
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out" "$scratch/c"
run_cell() {
    local tag=$1 arm=$2; shift 2
    local dir="$scratch/c/$harness-$tag"
    rm -rf "$dir"; mkdir -p "$dir"
    (cd "$here/../../../packages/e2e-tests" && TMPDIR="$dir" H298_ARM="$arm" timeout 900 bun "$here/cell-$harness.ts" "$tag" "$out" "$@" > "$out/$harness-$tag.log" 2>&1)
    echo "$tag $arm $* : exit $? : $(tail -1 "$out/$harness-$tag.log" | cut -c1-120)"
    rm -rf "$dir"
}
export -f run_cell
export harness scratch out here
grep -v '^#' "$cells" | grep -v '^$' | xargs -P "$parallel" -I{} bash -c 'run_cell {}'
