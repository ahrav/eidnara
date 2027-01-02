#!/bin/bash
# Outside seat h718: classes of rows of the cut-start arm (K-*).
f="$1"
jq -r 'def oc(x): (x|tostring) as $s | (try ($s|fromjson|(.outcome // .refusal // "?")) catch ($s|.[0:24]));
  [.n, (.cut_reached|tostring), ((.cut_start // "")|.[0:64]), ((.left_running // false)|tostring), (((.next_starts // [])|join(";"))|.[0:90]), oc(.a2), oc(.fresh), (.find|tostring), ((.bind_error // .harness_error // "")|.[0:90])] | @tsv' "$f" 2>&1 | sort -n |
awk -F'\t' '{k=$2; for(i=3;i<=NF;i++) k=k"|"$i; if(!(k in c)){order[++m]=k; f[k]=$1} c[k]++; l[k]=$1}
  END {print "count\tn\tcut reached|the cut start said|a daemon left running|next starts|a2|fresh put|find|err"; for(i=1;i<=m;i++){k=order[i]; print c[k]"\t"f[k]".."l[k]"\t"k}}'
