#!/bin/bash
# Seat h302, joint C: a typed sentence through the Pi plugin of A to the capture queue of the fixture daemon of B.
# Usage: c-pair.sh A B
S=/data/tsw/tmp/h302.eBtHty
A=$1; B=$2
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$S/out/C"
(cd "$S/ts/$A/packages/e2e-tests" && env TMPDIR="$S/t" timeout 900 bun h302-c-pi.ts "$S/bin/$B/direct_host_fixture" "$S/out/C/$A-$B.json" > "$S/out/C/$A-$B.log" 2>&1)
echo "C $A $B rc=$?"
