#!/bin/bash
# Seat h302, joint G: the case files and the client-side code of build A against the eidnara-host of build B.
# Usage: g-pair.sh A B
S=/data/tsw/tmp/h302.eBtHty
A=$1; B=$2
for set in v1 v2; do
  [ -d "$S/cases/$A/$set" ] || continue
  D="$S/d/g-$A-$B-$set"; rm -rf "$D"; mkdir -m 700 "$D"
  start=$(date +%s)
  (cd "$S" && timeout 2400 "$S/bin/$A/grid" "$S/bin/$B/eidnara-host" "$D" "$S/payload" "$S/cases/$A/$set" > "$S/out/G/$A-$B-$set.json" 2> "$S/out/G/$A-$B-$set.err")
  echo "G $A $B $set rc=$? in $(( $(date +%s) - start )) s"
  env -i XDG_DATA_HOME="$D" "$S/bin/$B/eidnara-host" stop < /dev/null > /dev/null 2>&1
  rm -rf "$D"
done
