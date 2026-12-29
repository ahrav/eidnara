#!/bin/bash
# snap.sh <root> <name>: with the daemon stopped, the inode and modification time of every file of the data root, a
# whole copy of the root, its census by row (census.sh), and for each SQLite file a checkpointed copy with the page
# list of SQLite's dbstat table, for the census below the row (phys.ts).
set -euo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
root="$1"; name="$2"; snap="$SCR/snap/$name"
state="$(host "$root" status 2>/dev/null | jq -r .state || true)"
[ "$state" = stopped ] || { echo "snap: the daemon under $root is $state, not stopped" >&2; exit 1; }
rm -rf "$snap"; mkdir -p "$snap/phys"
( cd "$SCR/$root" && find . -type f -printf '%p\t%i\t%T@\t%s\n' | LC_ALL=C sort ) > "$snap/inodes.tsv"
cp -a "$SCR/$root" "$snap/root"
"$TOOLS/census.sh" "$snap"
n=0; : > "$snap/phys/index.tsv"
while IFS= read -r -d '' file; do
  [ "$(head -c 15 "$file" 2>/dev/null | tr -d "\000")" = "SQLite format 3" ] || continue
  n=$((n + 1)); copy="$snap/phys/$n.db"
  cp "$file" "$copy"; for side in -wal -shm; do if [ -f "$file$side" ]; then cp "$file$side" "$copy$side"; fi; done
  wal="$(stat -c %s "$file-wal" 2>/dev/null || echo none)"
  sqlite3 "$copy" "pragma wal_checkpoint(truncate);" > /dev/null 2>&1 || true
  rm -f "$copy-wal" "$copy-shm"
  sqlite3 -separator "$(printf '\t')" "$copy" "select name, pageno, pagetype, ncell from dbstat order by pageno" > "$snap/phys/$n.dbstat.tsv" 2>/dev/null || true
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$n" "${file#"$snap/root/"}" "$(sqlite3 "$copy" 'pragma page_count')" "$(sqlite3 "$copy" 'pragma freelist_count')" "$wal" "$(sqlite3 "$copy" 'pragma auto_vacuum')" >> "$snap/phys/index.tsv"
done < <(find "$snap/root" -type f ! -name '*-wal' ! -name '*-shm' -print0 | LC_ALL=C sort -z)
echo "$name: $n SQLite files"
