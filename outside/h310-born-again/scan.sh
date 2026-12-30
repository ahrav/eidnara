#!/bin/bash
# scan.sh <root dir> <prefix>: with the daemon stopped, which files under the data root hold a marker of <prefix>, as
# plain bytes (grep -a) and as strings of the SQLite files; one line a file: distinct markers by road.
set -uo pipefail
dir="$1"; p="$2"
printf 'file\tdistinct markers by road (a b c d e f g h | ua ub)\thits\n'
grep -rlaE "${p}u?[a-h]0[1-5]" "$dir" 2>/dev/null | LC_ALL=C sort | while IFS= read -r f; do
  line=""
  for r in a b c d e f g h; do line="$line $(grep -aoE "${p}${r}0[1-5]" "$f" | sort -u | wc -l)"; done
  line="$line |"
  for r in ua ub; do line="$line $(grep -aoE "${p}${r}0[1-5]" "$f" | sort -u | wc -l)"; done
  printf '%s\t%s\t%s\n' "${f#"$dir"/}" "$line" "$(grep -aoE "${p}u?[a-h]0[1-5]" "$f" | wc -l)"
done
