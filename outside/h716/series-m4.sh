#!/bin/sh
# The fourth series of outside seat h716: the pass over 2,000 records on the prototype's third form, beside its second form and the tip, and the runs of the rule on the third form.
set -u
BIN=/home/tsw/research/outside/bin
OUT=/home/tsw/research/outside/records
run() {
  arm="$1"; host="$2"; test="$3"; name="$4"; shift 4
  env "$@" H716_ARM="$arm" H716_HOST_BIN="$BIN/$host" "$BIN/portable_build-proto3" "$test" --ignored --nocapture --test-threads=1 > "$OUT/$name.log" 2>&1
  echo "exit $?" >> "$OUT/$name.log"
  grep -o 'H716.*' "$OUT/$name.log" > "$OUT/$name.tsv"
}
TIP=eidnara-host-tip-41390cbc65
PROTO2=eidnara-host-proto-46cbfaa6d7
PROTO3=eidnara-host-proto3
run proto3 "$PROTO3" h716_m_ m4-2000-d-proto3-run1 H716_N=2000 H716_DEAD=200
run tip "$TIP" h716_m_ m4-2000-d-tip-run1 H716_N=2000 H716_DEAD=200
run proto3 "$PROTO3" h716_m_ m4-2000-d-proto3-run2 H716_N=2000 H716_DEAD=200
run proto2 "$PROTO2" h716_m_ m4-2000-d-proto2-run1 H716_N=2000 H716_DEAD=200
run proto3 "$PROTO3" h716_m_ m4-2000-d-proto3-run3 H716_N=2000 H716_DEAD=200
run proto3 "$PROTO3" h716_p_ proto3-p-run1
run proto3 "$PROTO3" h716_s_ proto3-s-run1
run proto3 "$PROTO3" h716_n_ proto3-n-run1
run proto3 "$PROTO3" h716_a_ proto3-a-run1
run proto3 "$PROTO3" h716_f_ proto3-f-run1 H716_DEAD_STEP=100
echo done > "$OUT/series-m4.done"
