#!/bin/bash
# truth.sh <label> <word>...: for each word, the count of its occurrences in the files of data root a (the installed
# payload under eidnara/lifecycle left out), by file (seat h407). This is what no operator's command prints.
S=/data/tsw/tmp/h407.idhBxC
label=$1; shift; R=${ROOT:-a}
cd $S/$R || exit 1
echo "## $label ($(date -u +%H:%M:%SZ))"
for w in "$@"; do
  out=""; total=0
  while IFS= read -r f; do
    c=$(grep -a -o -F -- "$w" "$f" 2>/dev/null | wc -l)
    if [ "$c" -gt 0 ]; then out="$out ${f#./}=$c"; total=$((total + c)); fi
  done < <(find . -type f -not -path './eidnara/lifecycle/*' | sort)
  echo "$w total=$total:$out"
done
