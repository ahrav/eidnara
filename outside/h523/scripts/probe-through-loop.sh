#!/usr/bin/env bash
# Outside seat h523: the through-program probe of every commit of the list from the tag contract-release-1 on.
awk -F'\t' '$1 ~ /^p(2[5-9]|[3-7][0-9])/ || $1 ~ /^tag-/ || $1=="tip"' ~/research/outside/probe-list.tsv | while IFS=$'\t' read -r label commit; do
  [ -f ~/research/outside/probe-through/"$label"/runs.tsv ] && continue
  ~/research/outside/probe-through.sh "$label" "$commit"
done
echo done
