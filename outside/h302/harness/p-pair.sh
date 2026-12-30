#!/bin/bash
# Seat h302, joint P: the Pi and the OpenCode plugin of build A in a scripted session against a running daemon of B.
# Usage: p-pair.sh A B
S=/data/tsw/tmp/h302.eBtHty
A=$1; B=$2
export PATH=/opt/node/line-24/bin:$PATH
D="$S/d/p-$A-$B"; rm -rf "$D"; mkdir -m 700 "$D"
host() { env -i XDG_DATA_HOME="$D" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$S/bin/$B/eidnara-host" "$@" < /dev/null; }
{
echo "== B=$B start"; host start --payload-dir "$S/payload"; echo "rc=$?"
touch "$D/eidnara/portable-seeding.marker"
cd "$S/ts/$A/packages/e2e-tests" || exit 1
echo "== pi"; env TMPDIR="$S/t" timeout 600 bun h302-p-pi.ts "$D/eidnara/run/connection.json" "$S/out/P/$A-$B-pi.json" "$S/bin/$B/eidnara-host" "$D" > "$S/out/P/$A-$B-pi.log" 2>&1; echo "rc=$?"
echo "== B status"; host status; echo "rc=$?"
echo "== opencode"; env TMPDIR="$S/t" timeout 900 bun h302-p-oc.ts "$D/eidnara/run/connection.json" "$S/out/P/$A-$B-oc.json" > "$S/out/P/$A-$B-oc.log" 2>&1; echo "rc=$?"
echo "== B status"; host status; echo "rc=$?"
echo "== B stop"; host stop; echo "rc=$?"
} > "$S/out/P/$A-$B-walk.log" 2>&1
grep -h -i 'another build\|wire\|incompatib\|refus' "$D/.eidnara-coordination/eidnara.log" 2>/dev/null | cut -c1-300 | head -20 > "$S/out/P/$A-$B-daemon-log.txt"
rm -rf "$D"
echo "P $A $B done"
