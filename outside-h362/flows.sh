#!/usr/bin/env bash
# The lines that differ between LEFT and RIGHT whose key stands outside the mask: "key<TAB><|><TAB>value".
# usage: flows.sh LEFT.set RIGHT.set MASK.keys
set -euo pipefail
export LC_ALL=C
~/research/outside/h362/cmp.sh "$1" "$2" | awk -F'\t' '{ side = substr($1, 1, 1); key = substr($1, 3); $1 = ""; print key "\t" side "\t" substr($0, 2) }' OFS='\t' \
  | sort -t $'\t' -k1,1 -s | join -t $'\t' -v1 - "$3"
