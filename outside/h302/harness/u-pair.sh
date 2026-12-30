#!/bin/bash
# Seat h302, joint U: an update and the way back with both parts of one age at each step. The Pi plugin and the
# daemon of build A write a rule, then those of build B over the same data root and project, then those of A again.
# Usage: u-pair.sh A B
S=/data/tsw/tmp/h302.eBtHty
A=$1; B=$2
export PATH=/opt/node/line-24/bin:$PATH
D="$S/d/u-$A-$B"; W="$S/t/u-$A-$B-w"; rm -rf "$D" "$W"; mkdir -m 700 "$D"; mkdir -p "$W" "$S/out/U"
host() { local v=$1; shift; env -i XDG_DATA_HOME="$D" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$S/bin/$v/eidnara-host" "$@" < /dev/null; }
step() { # version label
  local v=$1 label=$2
  echo "== $v start ($label)"; host "$v" start --payload-dir "$S/payload"; echo "rc=$?"
  (cd "$S/ts/$v/packages/e2e-tests" && env TMPDIR="$S/t" timeout 600 bun h302-u-pi.ts "$D/eidnara/run/connection.json" "$S/out/U/$A-$B-$label.json" "$W" "$label" > "$S/out/U/$A-$B-$label.log" 2>&1); echo "step rc=$?"
  echo "== $v stop"; host "$v" stop; echo "rc=$?"
}
{ step "$A" a0; step "$B" b; step "$A" a1; } > "$S/out/U/$A-$B-walk.log" 2>&1
grep -h -i 'store open failed\|baseline\|refus\|foreign' "$D/.eidnara-coordination/eidnara.log" 2>/dev/null | cut -c1-300 | head -20 > "$S/out/U/$A-$B-daemon-log.txt"
rm -rf "$D" "$W"
echo "U $A $B done"
