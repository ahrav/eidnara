#!/bin/bash
# near.sh <label>: the neighbours as they stand: `workspace show` of w-near and of the project pnear, and a SHA-256 over
# every line of a text dump of the Kernel store (a copy of its three files) that holds a neighbour's marked word or one
# of its eight object ids (seat h407). One line, appended to out/near.log.
S=/data/tsw/tmp/h407.idhBxC
label=$1; R=${ROOT:-a}; O=${OUT:-$S/out}
a=$($S/rig/host.sh $R workspace show --workspace w-near 2>/dev/null)
b=$($S/rig/host.sh $R workspace show --workspace any --directory $S/p/pnear 2>/dev/null | sed "s|$S|\$S|g")
rm -rf $S/t/kcopy; mkdir -p $S/t/kcopy; cp $S/$R/eidnara/context/kernel/kernel.sqlite* $S/t/kcopy/ 2>/dev/null
ids=$(grep -E ' (w-near|any) (near|pnear)-' $O/seed.log | grep -o 'mem_[0-9a-f]*' | paste -sd'|')
rows=$(sqlite3 $S/t/kcopy/kernel.sqlite .dump 2>/dev/null | grep -a -E "zqnear|zqpnear|$ids")
n=$(printf '%s\n' "$rows" | grep -c .)
h=$(printf '%s\n' "$rows" | sort | sha256sum | cut -c1-16); [ -n "$KEEP" ] && printf '%s\n' "$rows" | sort > $O/near-rows-$KEEP.txt
echo "$label | w-near $a | pnear $b | dump lines $n sha256 $h" | tee -a $O/near.log
rm -rf $S/t/kcopy
