#!/usr/bin/env bash
# Outside seat h523: the answer record of every state from the tag contract-release-1 on, and of the tip.
awk -F'\t' '$1 ~ /^p(2[5-9]|[3-7][0-9])/ || $1=="tip"' ~/research/outside/probe-list.tsv | while IFS=$'\t' read -r label commit; do
  [ -f ~/research/outside/probe-answers/"$label"/runs.tsv ] && continue
  ~/research/outside/probe-answers.sh "$label" "$commit"
done
echo done
