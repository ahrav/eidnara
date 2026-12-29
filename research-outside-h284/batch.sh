#!/bin/bash
# h284 rig: the forty runs. batch.sh <scratch> <outdir> <salt> <parallel> [filter]
# H284_FIXTURE names another build of the direct-host fixture; the default is target/release/examples/direct_host_fixture.
set -u
SCR=$1; OUT=$2; SALT=$3; PAR=$4; FILTER=${5:-.}
RIG=$(cd "$(dirname "$0")" && pwd)
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$OUT" "$SCR/r"
one() {
  h=$1; arm=$2; kind=$3
  dir="$SCR/r/$h$arm${kind:0:2}"
  rm -rf "$dir"; mkdir -p "$dir"
  cd "$RIG/../packages/e2e-tests" || exit 1
  start=$(date +%s)
  TMPDIR="$dir" timeout 900 bun "$RIG/run-$h.ts" "$kind" "$arm" "$OUT" "$SALT" > "$OUT/$h-$arm-$kind.log" 2>&1
  code=$?
  echo "$h $arm $kind exit=$code secs=$(( $(date +%s) - start ))" >> "$OUT/batch.log"
  rm -rf "$dir"
}
export -f one
export SCR OUT SALT RIG
for kind in 01binary 02image 03fivemb 04longline 05notebook 06ansidiff 07base64 08bomnul 09split 10error; do
  for h in oc pi; do for arm in L U; do echo "$h $arm $kind"; done; done
done | grep -E "$FILTER" | xargs -P "$PAR" -L 1 bash -c 'one $0 $1 $2'
echo "batch done $(date -u +%H:%M:%S)" >> "$OUT/batch.log"
