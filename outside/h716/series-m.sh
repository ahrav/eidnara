#!/bin/sh
# The measurement series of outside seat h716: the pass over many records, tip and prototype, one run after the other.
# Each run is the copied test program with the copied host program of its arm; the rows go to records/.
set -u
BIN=/home/tsw/research/outside/bin
OUT=/home/tsw/research/outside/records
run() {
  arm="$1"; host="$2"; name="$3"; shift 3
  env "$@" H716_ARM="$arm" H716_HOST_BIN="$BIN/$host" "$BIN/portable_build-e0d2b3a4e2" h716_m_ --ignored --nocapture --test-threads=1 > "$OUT/$name.log" 2>&1
  echo "exit $?" >> "$OUT/$name.log"
  grep -o 'H716.*' "$OUT/$name.log" > "$OUT/$name.tsv"
}
TIP=eidnara-host-tip-41390cbc65
PROTO=eidnara-host-proto-e0d2b3a4e2
run tip "$TIP" m-2000-d-tip-run2 H716_N=2000 H716_DEAD=200
run proto "$PROTO" m-2000-d-proto-run2 H716_N=2000 H716_DEAD=200
run tip "$TIP" m-2000-d-tip-run3 H716_N=2000 H716_DEAD=200
run proto "$PROTO" m-2000-d-proto-run3 H716_N=2000 H716_DEAD=200
run tip "$TIP" m-2000-z-tip-run1 H716_N=2000 H716_DEAD=200 H716_DEAD_KEYS=z
run proto "$PROTO" m-2000-z-proto-run1 H716_N=2000 H716_DEAD=200 H716_DEAD_KEYS=z
run proto "$PROTO" m-500-25000-proto-run1 H716_N=500 H716_DEAD=25000 H716_DEAD_STEP=250
run tip "$TIP" m-20000-d-tip-run1 H716_N=20000 H716_DEAD=2000 H716_DEAD_STEP=10
run proto "$PROTO" m-20000-d-proto-run1 H716_N=20000 H716_DEAD=2000 H716_DEAD_STEP=10
echo done > "$OUT/series-m.done"
