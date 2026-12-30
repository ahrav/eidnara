#!/bin/bash
# scan.sh <root dir>: which files under a data root hold a mark of either twin as plain bytes; one line a file.
set -uo pipefail
dir="$1"
printf 'file\tmirk (A)\tdovo (B)\n'
grep -rlaE '(mirk|dovo)[a-z]{1,2}[0-9]{2}' "$dir" 2>/dev/null | LC_ALL=C sort | while IFS= read -r f; do
  a="$(grep -aoE 'mirk[a-z]{1,2}[0-9]{2}' "$f" | sort -u | tr '\n' ' ')"; b="$(grep -aoE 'dovo[a-z]{1,2}[0-9]{2}' "$f" | sort -u | tr '\n' ' ')"
  printf '%s\t%s\t%s\n' "${f#"$dir"/}" "${a:--}" "${b:--}"
done
