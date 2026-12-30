#!/bin/bash
# collect.sh <results dir> [tag...]: the small records of each run (all runs under $SCR/ans where no tag is given), as
# they stand: the order of the meeting, the twins, the steps, what each tool answered, the marks by answer file and by
# request, the rows and the files of the data root that hold a mark. The requests in whole stay on the seat's host.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
dest="$1"; shift; tags=("$@"); [ ${#tags[@]} -eq 0 ] && mapfile -t tags < <(find "$SCR/ans" -maxdepth 1 -mindepth 1 -type d -printf '%f\n' | LC_ALL=C sort)
for tag in "${tags[@]}"; do
  src="$SCR/ans/$tag"; [ -d "$src" ] || continue; to="$dest/$tag"; rm -rf "$to"; mkdir -p "$to"
  for f in order.log twins.tsv sessions.txt a.steps.json b.steps.json requests.tsv wire.log host.log a.log b.log race.tsv erase.log facts.txt facts.tsv summary.txt table.tsv folds.tsv store.txt segments-by-time.txt daemon-log-lines.txt; do [ -f "$src/$f" ] && sed "s|$SCR|<scratch>|g" "$src/$f" > "$to/$f"; done
  [ -f "$src/counts.tsv" ] && grep -v 'extract-arrived' "$src/counts.tsv" > "$to/counts.tsv"
  for f in "$src"/scan*.tsv "$src"/rows*.txt "$src"/readers-*.out "$src"/*.strace.tsv "$src"/*.shared.tsv; do [ -f "$f" ] && sed "s|$SCR|<scratch>|g" "$f" | cut -c1-1200 > "$to/$(basename "$f")"; done
  for x in a b; do for f in "$src/$x"/*.out.json; do [ -f "$f" ] && sed "s|$SCR|<scratch>|g" "$f" > "$to/$x.$(basename "$f")"; done; done
done
find "$dest" -type f -empty -delete
du -sh "$dest" | cut -f1
# The census of two data roots: the places that both wrote, locked, bound or named in whole, and the read ones by directory.
for tag in "${tags[@]}"; do
  src="$SCR/ans/$tag"; to="$dest/$tag"; [ -f "$src/shared.tsv" ] || continue
  awk -F'\t' '$1 != "read" || $2 != "read"' "$src/shared.tsv" | sed "s|$SCR|<scratch>|g; s|$TMPDIR|<tmp>|g" > "$to/shared-not-read-only.tsv"
  awk -F'\t' '$1 == "read" && $2 == "read" { print $3 }' "$src/shared.tsv" | sed "s|^$SCR|<scratch>|; s|^$H320_REPO|<checkout>|" | awk -F/ '{ if ($1 == "<scratch>" || $1 == "<checkout>") print $1 "/" $2 "/" $3; else print "/" $2 "/" $3 }' | sort | uniq -c | sort -rn > "$to/shared-read-only-by-directory.txt"
  [ -f "$src/plugin-log-window.txt" ] && sed "s|$SCR|<scratch>|g" "$src/plugin-log-window.txt" | cut -c1-240 > "$to/plugin-log-window.txt"
done
# The OpenCode road: what each tool answered, the sessions, and the marks in the requests that each provider got.
for tag in "${tags[@]}"; do
  src="$SCR/ans/$tag"; to="$dest/$tag"; [ -f "$src/a.tools.json" ] || continue
  cp "$src"/a.tools.json "$src"/b.tools.json "$src"/a.sessions.json "$src"/b.sessions.json "$to/" 2>/dev/null
  for x in a b; do printf '%s: requests=%s mirk: %s dovo: %s\n' "$x" "$(jq length "$src/$x.requests.json")" "$(grep -aoE 'mirk[a-z]{1,2}[0-9]{2}' "$src/$x.requests.json" | sort | uniq -c | tr '\n' ' ')" "$(grep -aoE 'dovo[a-z]{1,2}[0-9]{2}' "$src/$x.requests.json" | sort | uniq -c | tr '\n' ' ')"; done > "$to/marks-in-requests.txt"
  grep -a 'memory capture drain failed' "$src/a.plugin.log" | head -2 | cut -c1-200 > "$to/capture-on-this-road.txt"
done
du -sh "$dest" | cut -f1
