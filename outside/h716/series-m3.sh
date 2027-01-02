#!/bin/sh
# The third series of outside seat h716: the pass over 2,000 records with a pass at the records' own orders ahead of it, tip and prototype in turn.
set -u
BIN=/home/tsw/research/outside/bin
OUT=/home/tsw/research/outside/records
run() {
  arm="$1"; host="$2"; name="$3"; shift 3
  env "$@" H716_ARM="$arm" H716_HOST_BIN="$BIN/$host" "$BIN/portable_build-final2" h716_m_ --ignored --nocapture --test-threads=1 > "$OUT/$name.log" 2>&1
  echo "exit $?" >> "$OUT/$name.log"
  grep -o 'H716.*' "$OUT/$name.log" > "$OUT/$name.tsv"
}
TIP=eidnara-host-tip-41390cbc65
PROTO=eidnara-host-proto-46cbfaa6d7
run tip "$TIP" m3-2000-d-tip-run1 H716_N=2000 H716_DEAD=200
run proto2 "$PROTO" m3-2000-d-proto2-run1 H716_N=2000 H716_DEAD=200
run tip "$TIP" m3-2000-d-tip-run2 H716_N=2000 H716_DEAD=200
run proto2 "$PROTO" m3-2000-d-proto2-run2 H716_N=2000 H716_DEAD=200
echo done > "$OUT/series-m3.done"
