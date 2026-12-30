#!/bin/bash
# count.sh <tag> <first prefix> <second prefix>: for each answer file of the second holder, how many distinct markers of
# the first holder it holds by road, and how many of the second holder's own.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
tag="$1"; p="$2"; q="$3"; out="$SCR/ans/$tag"
printf 'file\tfirst holder: distinct markers by road (a b c d e f g h | ua ub)\tsecond holder: distinct markers\n'
for f in "$out"/gw-*.out "$out"/tools.out "$out"/pi-fresh.out.json "$out"/pi-fresh.last-request.json "$out"/pi-same.out.json "$out"/pi-same.last-request.json "$out"/pi-same.extract-requests.json "$out"/pi-same-calls.out.json "$out"/pi-same-calls.last-request.json "$out"/pi-late.out.json "$out"/pi-late.last-request.json "$out"/pi-late.extract-requests.json "$out"/seed-*.out "$out"/gw2-*.out; do
  [ -f "$f" ] || continue
  line=""
  for r in a b c d e f g h; do line="$line $(grep -o "${p}${r}0[1-5]" "$f" | sort -u | wc -l)"; done
  line="$line |"
  for r in ua ub; do line="$line $(grep -o "${p}${r}0[1-5]" "$f" | sort -u | wc -l)"; done
  own="$(grep -o "${q}u\?[a-h]0[0-9]" "$f" | sort -u | tr '\n' ' ')"
  printf '%s\t%s\t%s\n' "$(basename "$f")" "$line" "$own"
done
