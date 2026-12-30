#!/bin/bash
# census.sh: `workspace show` of every workspace of both data roots, one word each: <root>:<name>=<memories><o|a>.
S=/data/tsw/tmp/h357.yZYnu0
one() { # root label id dir
  local line
  if [ "$4" = "-" ]; then line=$($S/rig/host.sh $1 workspace show --workspace "$3" 2>/dev/null); else line=$($S/rig/host.sh $1 workspace show --workspace "$3" --directory "$4" 2>/dev/null); fi
  local m=$(echo "$line" | jq -r '.memories // "?"' 2>/dev/null); local st=$(echo "$line" | jq -r '.state // "?"' 2>/dev/null)
  printf '%s:%s=%s%s ' "$1" "$2" "${m:-?}" "${st:0:1}"
}
one a alpha alpha -; one a beta beta -; one a alpha-2 alpha-2 -; one a Alpha Alpha -
one a P/alpha alpha $S/p/alpha; one a P/beta beta $S/p/beta; one a P/plain plain $S/p/plain
one b alpha alpha -; one b P/alpha alpha $S/p/alpha; one c alpha alpha -; one c P/alpha alpha $S/p/alpha
echo
