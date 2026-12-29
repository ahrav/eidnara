#!/bin/bash
# real-killsum.sh ROOT FINAL-REPORT: one line a kill trial of the product's daemon on ROOT: what stood at the kill
# (evidence, the object, the Memory Store's rows of the session, for each of the two messages) and at the end.
S=/data/tsw/tmp/h227.VVhLF8; root=$1; final=$2
for n in 00 01 02 03 04 05 06 07 08 09 10 11 12 13 14 15 16 17 18 19 20; do
  k=$(bun $S/lab/report.ts $root-rk$n-killed rk$n 2>/dev/null | grep -P "^rk$n\tplain[12]\t" | awk -F'\t' '{ r=($5 ~ /^bytes/) ? "live" : "ended"; o=($5 ~ /object:stands/) ? "stands" : "absent"; s=($6 ~ /none/) ? "store-none" : "store-rows"; printf "%s:%s/%s/%s ", $2, r, o, s }')
  f=$(grep -P "^rk$n\tplain[12]\t" $final | awk -F'\t' '{ o=($5 ~ /object:stands/) ? "stands" : "absent"; printf "%s:%s ", $2, o }')
  echo "rk$n killed[$k] final[$f]"
done
