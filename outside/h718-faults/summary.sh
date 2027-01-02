#!/bin/bash
# Outside seat h718: one line per class of rows of a sweep's file, and the store's rows per marker.
# usage: summary.sh <out.jsonl>
f="$1"
jq -r 'def oc(x): (x|tostring) as $s | (try ($s|fromjson|(.outcome // .refusal // "?")) catch ($s|.[0:24]));
  [.n, (.reached // "-"), oc(.a1), (if .a1b then (.a1b|map(oc(.))|join(">")) else "-" end), .g1_exit, (.daemon_alive|tostring), ((.restart // [])|join(",")), (.binds2|tostring), (.a2_sends|tostring), oc(.a2), oc(.a3),
   (if .read1 then oc(.read1) else "-" end), (if .read2 then oc(.read2) else "-" end),
   (try (.find|fromjson|.results|length|tostring) catch "?"), (.harness_error // "")] | @tsv' "$f" | sort -n |
awk -F'\t' '{k=$2; for(i=3;i<=NF;i++) k=k"|"$i; if(!(k in c)){order[++m]=k; f[k]=$1} c[k]++; l[k]=$1}
  END {print "count\tn\treached|a1|a1b|g1_exit|daemon_alive|restart|binds2|a2_sends|a2|a3|read1|read2|find|err"; for(i=1;i<=m;i++){k=order[i]; print c[k]"\t"f[k]".."l[k]"\t"k}}'
echo "--- store rows per marker (total rows, live rows), classes:"
cat "$f".final-w*.tsv | awk -F'\t' '$1=="row"{ if (match($5,/mk[a-z0-9]+n[0-9]+w[0-9]+e/)) { m=substr($5,RSTART,RLENGTH); t[m]++; if($4=="") live[m]++ } } $1=="integrity"{integ[$2]++} END { for (m in t) cls[t[m]"/"(live[m]+0)]++; for (c in cls) print cls[c]" markers with total/live = "c; for (i in integ) print "integrity "i": "integ[i]" stores" }'
