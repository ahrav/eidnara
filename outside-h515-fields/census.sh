#!/usr/bin/env bash
# seat h515: census.sh <root path> [label]: where one project's root stands under the data root of ROOT.
# Counts, table by table over each SQLite file (read-only, by its dump) and file by file over the rest, the rows and lines that hold
# the root's path by value (P) or the lower-case SHA-256 of its bytes (D), as text or inside a blob (the dump's hexadecimal form).
. /data/tsw/tmp/h515.PBlvGe/env.sh
root=$1; label=${2:-$1}
digest=$(printf %s "$root" | sha256sum | cut -c1-64)
hx() { printf %s "$1" | od -An -tx1 | tr -d ' \n'; }
hpath=$(hx "$root"); hdigest=$(hx "$digest")
echo "census of $label: path=$root digest=$digest"
for db in eidnara/context/kernel/kernel.sqlite eidnara/context/store.db; do
  f="$XDG_DATA_HOME/$db"; [ -f "$f" ] || continue
  sqlite3 -readonly "$f" .dump 2>/dev/null | awk -v p="$root" -v d="$digest" -v hp="$hpath" -v hd="$hdigest" -v db="$db" '
    /^INSERT INTO / { t=$3; gsub(/"/,"",t); sub(/\(.*/,"",t); rows[t]++
      isp = (index($0,p)>0 || index($0,hp)>0); isd = (index($0,d)>0 || index($0,hd)>0)
      if (isp) P[t]++; if (isd) D[t]++; if (isp||isd) any[t]++ }
    END { tp=0; td=0; ta=0; n=0
      for (t in any) { printf "  %-28s %-44s rows=%-7d with_path=%-6d with_digest=%-6d\n", db, t, rows[t], P[t]+0, D[t]+0; tp+=P[t]; td+=D[t]; ta+=any[t]; n++ }
      printf "  %s: %d tables of %d hold it, %d rows (path %d, digest %d)\n", db, n, length(rows), ta, tp, td }' | sort
done
echo "  other files under the data root (lines that hold it):"
( cd "$XDG_DATA_HOME" && find . -type f ! -name '*.sqlite' ! -name '*.sqlite-wal' ! -name '*.sqlite-shm' ! -name 'store.db*' ! -path '*/lifecycle/generations/*' -print0 | while IFS= read -r -d '' f; do
    p=$(grep -a -c -F -- "$root" "$f" 2>/dev/null); d=$(grep -a -c -F -- "$digest" "$f" 2>/dev/null)
    [ "${p:-0}" != 0 ] || [ "${d:-0}" != 0 ] && printf '  %-70s with_path=%s with_digest=%s\n' "$(echo "$f" | sed -E 's|/[0-9a-f]{2}/[0-9a-f]{40,}|/<xx>/<digest>|')" "${p:-0}" "${d:-0}"; done | sort | uniq -c | awk '{c=$1; $1=""; printf "  %s  (files: %d)\n", $0, c}' )
