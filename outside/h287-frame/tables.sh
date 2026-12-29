#!/bin/bash
# tables.sh [tokens]: one table an order from the snapshots of this scratch (table.sh), each step followed by its
# ".r" snapshot, the same state behind one restart. With "tokens" the names of both workspaces are first read anew
# from every snapshot (tokens.ts) and the censuses below the row are made anew.
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
cd "$H287_REPO"
if [ "${1:-}" = tokens ]; then
  # the heavy order o4 is left out: its ten thousand records of A would be followed id by id; in its table A's rows stand under "no name"
  all=""; for d in "$SCR"/snap/*/; do case "$d" in */o4-*) ;; *) all="$all ${d%/}";; esac; done
  bun "$TOOLS/tokens.ts" "$SCR/tok" "$SCR/fx/seeds-A.txt" "$SCR/fx/seeds-B.txt" $all
  rm -f "$SCR"/snap/*/phys/*.pages.tsv "$SCR"/snap/*/phys/*.cells.tsv
fi
steps() { local d n; for d in "$SCR"/snap/$1-*/; do n="$(basename "$d")"; case "$n" in *.r) ;; *) printf '%s ' "$n"; [ -d "$SCR/snap/$n.r" ] && printf '%s ' "$n.r";; esac; done; }
for o in o1 o2 o3 o4; do
  ls -d "$SCR"/snap/$o-*/ > /dev/null 2>&1 || continue
  first=""; [ "$o" = o1 ] && first="b0 b1"
  "$TOOLS/table.sh" "$SCR/tok" $first $(steps "$o") > "$SCR/table-$o.tsv"
done
echo "tables-done $(date -u +%T)"
