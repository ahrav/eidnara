#!/usr/bin/env bash
# Outside seat h523: the development-build probe of the listed labels, builds one after the other and at most four
# groups of runs at a time.
S=$(cat ~/research/outside/scratch-path)
for label in "$@"; do
  commit=$(awk -F'\t' -v l="$label" '$1==l {print $2}' ~/research/outside/probe-list.tsv)
  [ -n "$commit" ] || { echo "no label $label"; continue; }
  [ -f ~/research/outside/probe-dev/"$label"/done ] && continue
  while [ "$(ls "$S/devbin" 2>/dev/null | wc -l)" -ge 4 ]; do sleep 5; done
  ~/research/outside/probe-dev.sh "$label" "$commit" tip-fixtures="$S/dirs/tip-fixtures" tip-fixtures-version-2="$S/dirs/tip-fixtures-version-2" release1-fixtures="$S/dirs/release1-fixtures"
done
while [ "$(ls "$S/devbin" 2>/dev/null | wc -l)" -gt 0 ]; do sleep 5; done
echo done
