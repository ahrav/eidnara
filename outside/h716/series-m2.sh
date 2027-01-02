#!/bin/sh
# The second series of outside seat h716: the pass over 2,000 records with the prototype's final program, beside the tip.
set -u
BIN=/home/tsw/research/outside/bin
OUT=/home/tsw/research/outside/records
run() {
  arm="$1"; host="$2"; name="$3"; shift 3
  env "$@" H716_ARM="$arm" H716_HOST_BIN="$BIN/$host" "$BIN/portable_build-46cbfaa6d7" h716_m_ --ignored --nocapture --test-threads=1 > "$OUT/$name.log" 2>&1
  echo "exit $?" >> "$OUT/$name.log"
  grep -o 'H716.*' "$OUT/$name.log" > "$OUT/$name.tsv"
}
TIP=eidnara-host-tip-41390cbc65
PROTO=eidnara-host-proto-46cbfaa6d7
run proto2 "$PROTO" m-2000-d-proto2-run1 H716_N=2000 H716_DEAD=200
run tip "$TIP" m-2000-d-tip-run4 H716_N=2000 H716_DEAD=200
run proto2 "$PROTO" m-2000-d-proto2-run2 H716_N=2000 H716_DEAD=200
run tip "$TIP" m-2000-d-tip-run5 H716_N=2000 H716_DEAD=200
run proto2 "$PROTO" m-2000-d-proto2-run3 H716_N=2000 H716_DEAD=200
echo done > "$OUT/series-m2.done"
