#!/usr/bin/env bash
# Seat h205: one run of run.ts. Usage: one.sh <out-dir> <pi|opencode> <way> <A|B>
# H205_SCRATCH names a directory of your own under $TMPDIR (the daemon's data root, the harness's
# configuration and the Pi install cache go there); H205_FIXTURE names a built direct_host_fixture
# and defaults to the release example of this checkout.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
pkg="$(dirname "$here")"
root="$(cd "$pkg/../.." && pwd)"
: "${H205_SCRATCH:?set H205_SCRATCH to a directory of your own under TMPDIR}"
out="$1"; harness="$2"; way="$3"; phase="$4"
mkdir -p "$out" "$H205_SCRATCH/cache" "$H205_SCRATCH/t"
chmod 700 "$H205_SCRATCH/cache"
cd "$pkg" || exit 2
PATH=/opt/node/line-24/bin:$PATH \
XDG_CACHE_HOME="$H205_SCRATCH/cache" \
TMPDIR="$H205_SCRATCH/t" \
EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN="${H205_FIXTURE:-$root/target/release/examples/direct_host_fixture}" \
timeout 900 bun outside-h205/run.ts "$harness" "$way" "$phase" "$out/$harness-$way-$phase.json" > "$out/$harness-$way-$phase.log" 2>&1
echo "exit $?" >> "$out/$harness-$way-$phase.log"
