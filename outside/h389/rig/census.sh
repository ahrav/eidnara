#!/bin/bash
# census.sh [root]: `workspace show` of the workspaces of one data root, one word each: <name>=<memories><o|a>,
# or <name>=?(<the refusal's first words>) where show was refused. WS lists the ids (default: alpha beta).
S=/data/tsw/tmp/h389.lhcnPC
root=${1:-a}
for ws in ${WS:-alpha beta}; do
  line=$($S/rig/host.sh $root workspace show --workspace "$ws" 2>$S/t/census.err)
  m=$(echo "$line" | jq -r '.memories // empty' 2>/dev/null); st=$(echo "$line" | jq -r '.state // empty' 2>/dev/null)
  if [ -n "$m" ]; then printf '%s=%s%s ' "$ws" "$m" "${st:0:1}"; else printf '%s=?(%s) ' "$ws" "$(head -c 90 $S/t/census.err | tr '\n' ' ')"; fi
done
echo
