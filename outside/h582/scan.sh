#!/bin/bash
# Outside seat h582: searches every file under the directories given, as bytes, for each marker of the markers file
# (one a line: marker<TAB>what it is), and prints marker, what, the count of files that hold it, and those files with
# the count of places in each. The file connection.json holds the daemon's key and is left unread.
# Usage: scan.sh <markers.tsv> <dir>...
markers=$1; shift
while IFS=$'\t' read -r marker what; do
  [ -n "$marker" ] || continue
  hits=$(grep -r -a -o -F --exclude=connection.json -e "$marker" "$@" 2>/dev/null | cut -d: -f1 | sort | uniq -c | awk '{printf "%s%s x%s", sep, $2, $1; sep="; "}')
  n=$(printf '%s' "$hits" | awk -F'; ' '{print ($0=="") ? 0 : NF}')
  printf '%s\t%s\t%s\t%s\n' "$marker" "$what" "${n:-0}" "${hits:--}"
done < "$markers"
