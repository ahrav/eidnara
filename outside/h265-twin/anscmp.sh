#!/bin/bash
# anscmp.sh <answers dir before> <answers dir after>: the answers that two runs must give alike, file by file.
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
a="$1"; b="$2"; bad=0
for f in gateway-v1-sam.jsonl gateway-v2-pat.jsonl gateway-v2-unmapped.jsonl pi-search.json pi-block.txt pi-m0.txt pi-notes.jsonl pi-kernel-read.jsonl pi-status-counts.jsonl; do
  if cmp -s "$a/$f" "$b/$f"; then printf '%s\tequal\t%s bytes\n' "$f" "$(stat -c %s "$b/$f" 2>/dev/null)"; else printf '%s\tDIFFERENT\t%s lines differ\n' "$f" "$(diff "$a/$f" "$b/$f" | grep -c '^[<>]')"; bad=1; fi
done
exit $bad
