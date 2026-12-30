#!/bin/sh
# phases.sh <case directory> <out> <step number>: the readers' answers of one loaded step by phase (before the
# request, across the rebuild, behind the current record): how many, the median, the 95th and the longest wait in
# ms, and the answers. A step with no rebuild (load=) has the one phase.
dir=$1; out=${2:-run}; step=$3
samples=$dir/$out.$step.samples.tsv
first=$(awk -F'\t' 'NF>=7{print $4}' "$samples" | sort -n | head -1)
last=$(awk -F'\t' 'NF>=7{print $4}' "$samples" | sort -n | tail -1)
req=$(awk -F'\t' -v a="$first" -v b="$last" '$2=="the rebuild is requested" && $1>=a && $1<=b+5000{print $1}' "$dir/$out.events.tsv" | head -1)
cur=$(awk -F'\t' -v a="$first" -v b="$last" '$2=="the record is current" && $1>=a && $1<=b+5000{print $1}' "$dir/$out.events.tsv" | head -1)
if [ -n "$req" ] && [ -n "$cur" ]; then
  echo "step $step: requested at $req ms, current at $cur ms: $((cur-req)) ms"
else
  req=999999999; cur=999999999; echo "step $step: no rebuild"
fi
awk -F'\t' -v req="$req" -v cur="$cur" '
NF>=7 {
  start=$4; ms=$5/1000; end=start+ms
  phase = (end < req) ? "1-before" : (start >= cur) ? "3-behind" : "2-across"
  told=$6; gsub(/\[[^]]*\]/,"[..]",told)
  key=phase "\t" $2
  n[key]++; v[key,n[key]]=ms
  a[key "\t" told]++
}
END {
  for (key in n) {
    m=n[key]; for(i=1;i<=m;i++) s[i]=v[key,i]
    cnt=asort(s)
    q=int(m*0.95); if (q<1) q=1
    printf "%s\tn=%d\tp50=%.1f\tp95=%.1f\tmax=%.1f\n", key, m, s[int((m+1)/2)], s[q], s[m]
    delete s
  }
  for (k in a) printf "  %s\t%d\n", k, a[k]
}' "$samples" | sort
