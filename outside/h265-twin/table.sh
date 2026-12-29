#!/bin/bash
# table.sh <tokens dir> <baseline for the answers> <snapshot> <snapshot> ...: one line a step: what changed between each
# snapshot and the one before it, by whose rows they are, and the control's answers against the baseline's.
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
tok="$1"; base="$2"; shift 2
printf '| step | rows of A | rows of the control | rows held by both names | rows that name neither | evidence objects | control answers equal to the baseline |\n| --- | --- | --- | --- | --- | --- | --- |\n'
prev=""
for s in "$@"; do
  if [ -n "$prev" ]; then
    out="$SCR/snap/$s/vs-$prev"
    ( cd "$H265_REPO" && bun "$TOOLS/compare.ts" "$SCR/snap/$prev" "$SCR/snap/$s" "$tok" "$out" > "$out.txt" 2>&1 )
    sum() { awk -F'\t' -v a="$1" -v b="$2" 'NR>1 {n+=$a+$b} END {print n+0}' "$out/rows-summary.tsv"; }
    objs="+$(grep -c -P '^added\t.*/artifacts/objects/' "$out/files.tsv") -$(grep -c -P '^removed\t.*/artifacts/objects/' "$out/files.tsv")"
    if [ -d "$SCR/snap/$s/answers-zeta" ]; then
      eq="$("$TOOLS/anscmp.sh" "$SCR/snap/$base/answers-zeta" "$SCR/snap/$s/answers-zeta" | grep -c -P '\tequal\t') of 9"
    else eq="not asked"; fi
    printf '| %s | %s | %s | %s | %s | %s | %s |\n' "$prev -> $s" "$(sum 3 4)" "$(( $(sum 5 6) + $(sum 7 8) ))" "$(sum 9 10)" "$(sum 11 12)" "$objs" "$eq"
  fi
  prev="$s"
done
