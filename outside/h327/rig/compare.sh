#!/bin/bash
# Lays the second run of each telling beside its first: compare.sh  (prints the rows that differ, less the seconds)
S=/data/tsw/tmp/h327.plUT
cd $S/rig
norm() { sed -n '3,$p' | sed "s/$1 |/ |/" | awk -F'|' 'BEGIN{OFS="|"} {NF=NF-2; print}' | sed 's/ *$//'; }
/usr/bin/bun table.ts "" | norm "" > $S/t/rows-RN-1.txt
/usr/bin/bun table.ts -RN2 | norm "-RN2" > $S/t/rows-RN-2.txt
/usr/bin/bun table.ts -NT | norm "-NT" > $S/t/rows-NT-1.txt
/usr/bin/bun table.ts -NT2 | norm "-NT2" > $S/t/rows-NT-2.txt
for p in RN NT; do
  echo "$p: first run $(wc -l < $S/t/rows-$p-1.txt) rows, second run $(wc -l < $S/t/rows-$p-2.txt) rows, rows of the second run that equal the first's: $(grep -c -F -x -f $S/t/rows-$p-1.txt $S/t/rows-$p-2.txt)"
  grep -v -F -x -f $S/t/rows-$p-1.txt $S/t/rows-$p-2.txt | sed "s/^/  differs ($p, second run): /"
done
