#!/bin/bash
# reset.sh [root]: back to the base census (alpha 6 open, beta 4 open): restore what is archived, seed what was taken.
S=/data/tsw/tmp/h389.lhcnPC
root=${1:-a}; gen=$(date +%H%M%S)
fix() { # id base tag
  local line=$($S/rig/host.sh $root workspace show --workspace "$1" 2>/dev/null)
  local m=$(echo "$line" | jq -r .memories); local st=$(echo "$line" | jq -r .state)
  [ "$st" = "archived" ] && $S/rig/host.sh $root workspace restore --workspace "$1" --operator h389-reset >/dev/null 2>&1
  if [ -n "$m" ] && [ "$m" != "null" ] && [ "$m" -lt "$2" ]; then $S/rig/seed.sh $root "$1" - $(( $2 - m )) "$3g$gen" > /dev/null; fi
}
fix alpha 6 Aalpha; fix beta 4 Abeta
$S/rig/census.sh $root
