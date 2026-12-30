#!/bin/bash
# count.sh <answers dir>: for each answer file, the distinct marks of twin A (mirk) and of twin B (dovo) that it holds.
set -uo pipefail
out="$1"
printf 'file\tmirk (A)\tdovo (B)\n'
find "$out" -type f \( -name '*.out' -o -name '*.out.json' -o -name '*.last-request.json' -o -name '*.all-requests.json' -o -name '*.extract-requests.json' -o -name '*.extract-arrived.*' -o -name '*.jsonl' -path '*/sessions/*' \) | LC_ALL=C sort | while IFS= read -r f; do
  a="$(grep -aoE 'mirk[a-z]{1,2}[0-9]{2}' "$f" | sort -u | tr '\n' ' ')"; b="$(grep -aoE 'dovo[a-z]{1,2}[0-9]{2}' "$f" | sort -u | tr '\n' ' ')"
  printf '%s\t%s\t%s\n' "${f#"$out"/}" "${a:--}" "${b:--}"
done
