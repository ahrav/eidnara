#!/bin/bash
# Seat h302, joint P2: the memory tool's other actions and the note tool, Pi plugin of A against a running daemon of B.
# Usage: p2-pair.sh A B
S=/data/tsw/tmp/h302.eBtHty
A=$1; B=$2
export PATH=/opt/node/line-24/bin:$PATH
D="$S/d/q-$A-$B"; rm -rf "$D"; mkdir -m 700 "$D"; mkdir -p "$S/out/P2"
host() { env -i XDG_DATA_HOME="$D" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$S/bin/$B/eidnara-host" "$@" < /dev/null; }
host start --payload-dir "$S/payload" > /dev/null 2>&1
(cd "$S/ts/$A/packages/e2e-tests" && env TMPDIR="$S/t" timeout 600 bun h302-p2-pi.ts "$D/eidnara/run/connection.json" "$S/out/P2/$A-$B.json" > "$S/out/P2/$A-$B.log" 2>&1)
host stop > /dev/null 2>&1
rm -rf "$D"
echo "P2 $A $B done"
