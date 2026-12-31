#!/bin/bash
# census.sh [tag]: `workspace show` of every workspace of both data roots, one word each:
# <root>:<name>=<memories>/<kept for one person><first letter of the state>   (seat h482, after h370)
S=/data/tsw/tmp/h482.IDlIqV
TAG=${1:-w1}; A=${A:-a}; B=${B:-b}
one() { # root label id dir
  local line
  if [ "$4" = "-" ]; then line=$($S/rig/host.sh $1 workspace show --workspace "$3" 2>/dev/null); else line=$($S/rig/host.sh $1 workspace show --workspace "$3" --directory "$4" 2>/dev/null); fi
  local m=$(echo "$line" | jq -r '.memories // "?"' 2>/dev/null); local k=$(echo "$line" | jq -r '.kept_for_one_person // "?"' 2>/dev/null); local st=$(echo "$line" | jq -r '.state // "?"' 2>/dev/null)
  printf '%s:%s=%s/%s%s ' "$1" "$2" "${m:-?}" "${k:-?}" "${st:0:1}"
}
one $A alpha alpha -; one $A beta beta -; one $A Alpha Alpha -; one $A P/proj any $S/p-$TAG/proj; one $A P/proj2 any $S/p-$TAG/proj2
one $B ${NB:-alpha} ${NB:-alpha} -; one $B gamma gamma -; one $B alpha-from-a alpha-from-a -; one $B Q/proj any $S/q-$TAG/proj; one $B Q/proj2 any $S/q-$TAG/proj2
echo
