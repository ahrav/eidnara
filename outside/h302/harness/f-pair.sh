#!/bin/bash
# Seat h302, joint F: a session of 16 turns at a window of 20,000 tokens, folded by the fixture daemon of B and applied
# by the Pi plugin of A. Usage: f-pair.sh A B
S=/data/tsw/tmp/h302.eBtHty
A=$1; B=$2
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$S/out/F"
(cd "$S/ts/$A/packages/e2e-tests" && env TMPDIR="$S/t" timeout 900 bun h302-f-pi.ts "$S/bin/$B/direct_host_fixture" "$S/out/F/$A-$B.json" 16 > "$S/out/F/$A-$B.log" 2>&1)
echo "F $A $B rc=$?"
