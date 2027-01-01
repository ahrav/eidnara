#!/usr/bin/env bash
# Outside seat h523: the probe of every commit of the list, one after the other.
while IFS=$'\t' read -r label commit; do
  [ -f ~/research/outside/probe/"$label"/meta.tsv ] && continue
  ~/research/outside/probe.sh "$label" "$commit"
done < ~/research/outside/probe-list.tsv
echo done
