#!/bin/bash
# Seat h302, joint G with the tolerant switch: the version 2 case files of build A, read as the contract's own decoder
# reads an answer, against the eidnara-host of build B. Usage: gt-pair.sh A B
S=/data/tsw/tmp/h302.eBtHty
A=$1; B=$2
D="$S/d/gt-$A-$B"; rm -rf "$D"; mkdir -m 700 "$D"
(cd "$S" && H302_TOLERANT=1 timeout 2400 "$S/bin/$A/grid-tolerant" "$S/bin/$B/eidnara-host" "$D" "$S/payload" "$S/cases/$A/v2" > "$S/out/GT/$A-$B-v2.json" 2> "$S/out/GT/$A-$B-v2.err")
echo "GT $A $B rc=$?"
env -i XDG_DATA_HOME="$D" "$S/bin/$B/eidnara-host" stop < /dev/null > /dev/null 2>&1
rm -rf "$D"
