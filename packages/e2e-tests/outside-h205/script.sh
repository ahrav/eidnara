#!/usr/bin/env bash
# Seat h205: one scripted run. Usage: script.sh <out-dir> <pi|opencode> <name>   (reads scripts/<name>.json)
# H205_SCRATCH and H205_FIXTURE as in one.sh.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
pkg="$(dirname "$here")"
root="$(cd "$pkg/../.." && pwd)"
: "${H205_SCRATCH:?set H205_SCRATCH to a directory of your own under TMPDIR}"
out="$1"; harness="$2"; name="$3"
mkdir -p "$out" "$H205_SCRATCH/cache" "$H205_SCRATCH/t"
chmod 700 "$H205_SCRATCH/cache"
cd "$pkg" || exit 2
PATH=/opt/node/line-24/bin:$PATH \
XDG_CACHE_HOME="$H205_SCRATCH/cache" \
TMPDIR="$H205_SCRATCH/t" \
H205_SCRIPT="$here/scripts/$name.json" \
H205_LOG="$out/$harness-$name.hostlog" \
EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN="${H205_FIXTURE:-$root/target/release/examples/direct_host_fixture}" \
timeout 900 bun outside-h205/run.ts "$harness" right S "$out/$harness-$name.json" > "$out/$harness-$name.log" 2>&1
echo "exit $?" >> "$out/$harness-$name.log"
