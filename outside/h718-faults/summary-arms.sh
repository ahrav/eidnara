#!/bin/bash
# Outside seat h718: classes of rows of the tool-mode arm (T-*) and of the ended-gateway arm (G-*).
f="$1"
if jq -e 'select(.arm=="tools")' "$f" > /dev/null 2>&1; then
jq -r '[.n, (.reached|tostring), (.r1.outcome // .r1.raw // "?"), (if (.r1.second // "")|test("has ended") then "ended-said" else "ended-not-said" end),
  (if (.r1.second // "")|test("same `write_id`") then "same-id-said" else "same-id-not-said" end), (.s1_own_exit|tostring), ((.restart // [])|join(",")),
  (.r2_sends|tostring), (.r2.outcome // "?"), (.r3.outcome // "?"), (.read1 // "-"), (.read2 // "-"), (.find|tostring), (.harness_error // "")] | @tsv' "$f" | sort -n |
awk -F'\t' '{k=$2; for(i=3;i<=NF;i++) k=k"|"$i; if(!(k in c)){order[++m]=k; f[k]=$1} c[k]++; l[k]=$1}
  END {print "count\tn\treached|r1|ended said|same id said|server own exit|restart|r2_sends|r2|r3|read1|read2|find|err"; for(i=1;i<=m;i++){k=order[i]; print c[k]"\t"f[k]".."l[k]"\t"k}}'
else
jq -r 'def oc(x): (x|tostring) as $s | (try ($s|fromjson|(.outcome // .refusal // "?")) catch ($s|.[0:24]));
  [.n, (if (.victim // "")|test("DELAYED") then "held" else "not-held" end), oc(.a1), (.g1_signal|tostring), (.a2_sends|tostring), oc(.a2), oc(.a3),
   (if .read1 then oc(.read1) else "-" end), (if .read2 then oc(.read2) else "-" end), (try (.find|fromjson|.results|length|tostring) catch "?"),
   (.daemon_alive|tostring), (.harness_error // "")] | @tsv' "$f" | sort -n |
awk -F'\t' '{k=$2; for(i=3;i<=NF;i++) k=k"|"$i; if(!(k in c)){order[++m]=k; f[k]=$1} c[k]++; l[k]=$1}
  END {print "count\tn\theld|a1 within 120 ms|g1 signal|a2_sends|a2|a3|read1|read2|find|daemon alive|err"; for(i=1;i<=m;i++){k=order[i]; print c[k]"\t"f[k]".."l[k]"\t"k}}'
fi
echo "--- store rows per marker (total rows, live rows), classes:"
cat "$f".final-w*.tsv | awk -F'\t' '$1=="row"{ if (match($5,/mk[a-z0-9]+n[0-9]+w[0-9]+e/)) { m=substr($5,RSTART,RLENGTH); t[m]++; if($4=="") live[m]++ } } $1=="integrity"{integ[$2]++} END { for (m in t) cls[t[m]"/"(live[m]+0)]++; for (c in cls) print cls[c]" markers with total/live = "c; for (i in integ) print "integrity "i": "integ[i]" stores" }'
