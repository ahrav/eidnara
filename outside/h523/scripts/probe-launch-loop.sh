#!/usr/bin/env bash
# Outside seat h523: the launch probe of every state from the tag contract-release-1 on, of the tag and of the tip.
awk -F'\t' '$1 ~ /^p(2[5-9]|[3-7][0-9])/ || $1=="tip" || $1=="tag-contract-release-1"' ~/research/outside/probe-list.tsv | tac | while IFS=$'\t' read -r label commit; do
  [ -f ~/research/outside/probe-launch/"$label"/runs.tsv ] && continue
  ~/research/outside/probe-launch.sh "$label" "$commit"
done
echo done
