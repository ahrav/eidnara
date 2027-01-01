#!/bin/bash
# scan.sh <person> <needle>...: for each needle, each file of the person's data root, harness directories, configuration and temporary
# directory whose bytes hold it (grep -a -o -F, as a person with the README in hand would look), with the count of occurrences, and
# each file whose name holds it. The project's own files are left out. One line a hit; a needle with no hit prints "<needle> none".
S=/data/tsw/tmp/h573.Gg9KuU
p=$1; shift
for needle in "$@"; do
  hits=0
  while IFS= read -r -d '' file; do
    n=$(grep -a -o -F -- "$needle" "$file" 2>/dev/null | wc -l)
    if [ "$n" -gt 0 ]; then printf '%s\t%s\t%s\n' "$needle" "${file#"$S/$p"/}" "$n"; hits=$((hits+1)); fi
  done < <(find "$S/$p/.local/share" "$S/$p/.pi" "$S/$p/.config" "$S/t/$p" -type f -print0 2>/dev/null)
  while IFS= read -r path; do printf '%s\t%s\tname\n' "$needle" "${path#"$S/$p"/}"; hits=$((hits+1)); done < <(find "$S/$p/.local/share" "$S/t/$p" -name "*$needle*" 2>/dev/null)
  if [ ${#needle} -eq 64 ]; then
    while IFS= read -r path; do printf '%s\t%s\tname (artifact)\n' "$needle" "${path#"$S/$p"/}"; hits=$((hits+1)); done < <(find "$S/$p/.local/share" -path "*/${needle:0:2}/${needle:2}" 2>/dev/null)
  fi
  [ "$hits" -eq 0 ] && printf '%s\tnone\n' "$needle"
done
