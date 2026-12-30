#!/bin/bash
# Seat h302, joints C and F in OpenCode: a typed sentence and a folded session through the OpenCode plugin of A at the
# direct-host fixture of B. Usage: cf-pair.sh A B
S=/data/tsw/tmp/h302.eBtHty
A=$1; B=$2
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$S/out/CF"
(cd "$S/ts/$A/packages/e2e-tests" && env TMPDIR="$S/t" timeout 900 bun h302-cf-oc.ts "$S/bin/$B/direct_host_fixture" "$S/out/CF/$A-$B.json" > "$S/out/CF/$A-$B.log" 2>&1)
echo "CF $A $B rc=$?"
