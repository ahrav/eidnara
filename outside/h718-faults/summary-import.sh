#!/bin/bash
# Outside seat h718: classes of rows of the import arm (I-*).
f="$1"
jq -r '[.n, (.reached|tostring), ((.first // "")|sub("line [0-9]+";"line N")|sub("[0-9]+ lines are";"K lines are")|.[0:150]), ((.again // [])|length|tostring), (((.again // [])|last // "")|.[0:44]), (.show // "" | .[0:40]), (.found // ""), (.harness_error // "")] | @tsv' "$f" | sort -n |
awk -F'\t' '{k=$2; for(i=3;i<=NF;i++) k=k"|"$i; if(!(k in c)){order[++m]=k; f[k]=$1} c[k]++; l[k]=$1}
  END {print "count\tn\treached|the first run said|runs behind the start|the last of them|show|found|err"; for(i=1;i<=m;i++){k=order[i]; print c[k]"\t"f[k]".."l[k]"\t"k}}'
echo "--- the store: scopes by rows/live rows"
cat "$f".final-i*.tsv | awk -F'\t' '$1=="scope"{c[$3"/"$4]++} $1=="integrity"{i[$2]++} END {for (k in c) print c[k]" scopes with rows/live = "k; for (k in i) print "integrity "k": "i[k]" stores"}'
