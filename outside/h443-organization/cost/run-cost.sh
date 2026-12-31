#!/bin/bash
# run-cost.sh : the whole table of cost.sh, three repetitions of every row, the repetitions interleaved.
S=/data/tsw/tmp/h443.hxwF8f
out="$S/c/cost-all.tsv"
: > "$out"
for rep in 1 2 3; do
  for K in 1 2 4 8; do
    timeout 600 "$S/cost.sh" each "$K" "$rep" >> "$out" 2>> "$S/c/cost-all.err"
    echo "exit	each	$K	$rep	$?" >> "$out"
  done
  for K in 1 2 4 8; do
    GBIN="$S/bin/eidnara-host-proto-release" timeout 600 "$S/cost.sh" one "$K" "$rep" >> "$out" 2>> "$S/c/cost-all.err"
    echo "exit	one	$K	$rep	$?" >> "$out"
  done
  GBIN="$S/bin/eidnara-host-proto-release" timeout 600 "$S/cost.sh" seq 8 "$rep" >> "$out" 2>> "$S/c/cost-all.err"
  echo "exit	seq	8	$rep	$?" >> "$out"
done
date -u > "$S/c/cost-all.done"
