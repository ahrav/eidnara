#!/bin/bash
# collect.sh <results dir> [tag...]: the small records of each run (all runs under $SCR/ans where no tag is given), as
# they stand: the order of the meeting, the twins, the steps, what each tool answered, the marks by answer file and by
# request, the rows and the files of the data root that hold a mark. The requests in whole stay on the seat's host.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
dest="$1"; shift; tags=("$@"); [ ${#tags[@]} -eq 0 ] && mapfile -t tags < <(find "$SCR/ans" -maxdepth 1 -mindepth 1 -type d -printf '%f\n' | LC_ALL=C sort)
for tag in "${tags[@]}"; do
  src="$SCR/ans/$tag"; [ -d "$src" ] || continue; to="$dest/$tag"; rm -rf "$to"; mkdir -p "$to"
  for f in order.log twins.tsv sessions.txt a.steps.json b.steps.json requests.tsv wire.log host.log a.log b.log race.tsv erase.log facts.txt table.tsv; do [ -f "$src/$f" ] && sed "s|$SCR|<scratch>|g" "$src/$f" > "$to/$f"; done
  [ -f "$src/counts.tsv" ] && grep -v 'extract-arrived' "$src/counts.tsv" > "$to/counts.tsv"
  for f in "$src"/scan*.tsv "$src"/rows*.txt "$src"/readers-*.out "$src"/*.strace.tsv "$src"/*.shared.tsv; do [ -f "$f" ] && sed "s|$SCR|<scratch>|g" "$f" | cut -c1-1200 > "$to/$(basename "$f")"; done
  for x in a b; do for f in "$src/$x"/*.out.json; do [ -f "$f" ] && sed "s|$SCR|<scratch>|g" "$f" > "$to/$x.$(basename "$f")"; done; done
done
find "$dest" -type f -empty -delete
du -sh "$dest" | cut -f1
