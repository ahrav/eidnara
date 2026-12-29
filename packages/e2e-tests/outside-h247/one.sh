#!/usr/bin/env bash
# Seat h247: one class in one harness on one build. Usage: one.sh <scratch> <build-dir-name> <pi|oc> <class> <out-dir>
# <scratch>/<build-dir-name> is a checkout with a release build of the fixture and this directory copied in.
set -u
scratch="$1"; build="$2"; harness="$3"; klass="$4"; out="$5"
pkg="$scratch/$build/packages/e2e-tests"
mkdir -p "$out" "$scratch/cache" "$scratch/t"
chmod 700 "$scratch/cache"
cd "$pkg" || exit 2
PATH=/opt/node/line-24/bin:$PATH \
XDG_CACHE_HOME="$scratch/cache" \
TMPDIR="$scratch/t" \
EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN="$scratch/$build/target/release/examples/direct_host_fixture" \
timeout 900 bun "outside-h247/$harness.ts" "$klass" "$out" > "$out/$harness-$klass.log" 2>&1
echo "exit $?" >> "$out/$harness-$klass.log"
tail -n 2 "$out/$harness-$klass.log" | tr '\n' ' '; echo
