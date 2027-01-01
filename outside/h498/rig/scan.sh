#!/bin/bash
# scan.sh <data root> <needle>...: for each needle, each file under the data root whose bytes hold it (grep -a -F, as a
# person with the README in hand would look), with the count of occurrences, and each file or directory whose name holds
# it. A needle that is 64 hex digits is also looked for as an artifact's name, objects/<two digits>/<the rest>.
# One line a hit: needle, place below the root, count or "name". A needle with no hit prints "<needle> none".
root=$1; shift
for needle in "$@"; do
  hits=0
  while IFS= read -r -d '' file; do
    n=$(grep -a -o -F -- "$needle" "$file" 2>/dev/null | wc -l)
    if [ "$n" -gt 0 ]; then printf '%s\t%s\t%s\n' "$needle" "${file#"$root"/}" "$n"; hits=$((hits+1)); fi
  done < <(find "$root" -type f -print0 2>/dev/null)
  while IFS= read -r path; do printf '%s\t%s\tname\n' "$needle" "${path#"$root"/}"; hits=$((hits+1)); done < <(find "$root" -name "*$needle*" 2>/dev/null)
  if [ ${#needle} -eq 64 ]; then
    while IFS= read -r path; do printf '%s\t%s\tname (artifact)\n' "$needle" "${path#"$root"/}"; hits=$((hits+1)); done < <(find "$root" -path "*/${needle:0:2}/${needle:2}" 2>/dev/null)
  fi
  [ "$hits" -eq 0 ] && printf '%s\tnone\n' "$needle"
done
