#!/usr/bin/env bash
# Outside seat h523: the build probe of every commit of the list, newest first, one after the other.
S=$(cat ~/research/outside/scratch-path)
tac ~/research/outside/probe-list.tsv | while IFS=$'\t' read -r label commit; do
  [ -f ~/research/outside/probe-build/"$label"/meta.tsv ] && continue
  ~/research/outside/probe-build.sh "$label" "$commit" release1-fixtures="$S/dirs/release1-fixtures" rel1229-fixtures="$S/dirs/rel1229-fixtures" rel1229-fixtures-version-2="$S/dirs/rel1229-fixtures-version-2"
done
echo done
