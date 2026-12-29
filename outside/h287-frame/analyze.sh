#!/bin/bash
# analyze.sh <tokens dir> <before snapshot name> <after snapshot name>: what changed between two snapshots of one data
# root, by whose names the changed thing holds. Writes <after>/vs-<before>/ (the detail files of compare.ts, filecmp.ts
# and physcmp.ts) and prints one tab-separated line:
#   step | Kernel rows changed A,B,AB,X,G | Memory Store rows changed A,B,AB,X,G | search rows changed A,B,AB,X,G |
#   files of B (content changed, added, removed, rewritten with equal content) | files X | files G | files A |
#   then for each SQLite file: path | pages before | pages changed A,B,AB,X,G | pages of B before |
#   cells of B moved,changed,gone,new | cells of AB | cells of X and G | cells of A
# A row, page, cell or file is B's where it holds a name of B alone, AB where it holds names of both, X where it holds
# only a name that rows of both hold, G where it holds none.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
tok="$1"; prev="$2"; cur="$3"; out="$SCR/snap/$cur/vs-$prev"; mkdir -p "$out"
( cd "$H287_REPO" && bun "$TOOLS/compare.ts" "$SCR/snap/$prev" "$SCR/snap/$cur" "$tok" "$out" > "$out/compare.txt" 2>&1 )
sums() { awk -F'\t' -v s="$1" 'NR>1 && $1==s {a+=$3+$4; b+=$5+$6; ab+=$7+$8; x+=$9+$10; g+=$11+$12} END {printf "%d,%d,%d,%d,%d", a, b, ab, x, g}' "$out/rows-summary.tsv"; }
line="$prev -> $cur	$(sums kernel)	$(sums store)	$(sums search)"
line="$line	$( cd "$H287_REPO" && bun "$TOOLS/filecmp.ts" "$SCR/snap/$prev" "$SCR/snap/$cur" "$tok" "$out/files-detail.tsv" )"
phys() { # <snapshot name>: the census below the row of each SQLite file, once
  local snap="$SCR/snap/$1" n path rest
  while IFS=$'\t' read -r n path rest; do
    [ -f "$snap/phys/$n.pages.tsv" ] || ( cd "$H287_REPO" && bun "$TOOLS/phys.ts" "$snap/phys/$n.db" "$snap/phys/$n.dbstat.tsv" "$tok" "$snap/phys/$n" > /dev/null )
  done < "$snap/phys/index.tsv"
}
phys "$prev"; phys "$cur"
while IFS=$'\t' read -r n path rest; do
  pn="$(awk -F'\t' -v p="$path" '$2==p {print $1}' "$SCR/snap/$prev/phys/index.tsv")"
  [ -n "$pn" ] || { line="$line	$path	new file"; continue; }
  line="$line	$(basename "$path")	$( cd "$H287_REPO" && bun "$TOOLS/physcmp.ts" "$SCR/snap/$prev/phys/$pn" "$SCR/snap/$cur/phys/$n" "$out/phys-$(basename "$path").tsv" )"
done < "$SCR/snap/$cur/phys/index.tsv"
printf '%s\n' "$line"
