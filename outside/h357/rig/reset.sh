#!/bin/bash
# reset.sh: bring both roots back to the base census: restore what is archived, seed what a delete took.
S=/data/tsw/tmp/h357.yZYnu0
gen=$(date +%H%M%S)
fix() { # root label id dir base tag
  local args=(--workspace "$3"); [ "$4" != "-" ] && args+=(--directory "$4")
  local line=$($S/rig/host.sh $1 workspace show "${args[@]}" 2>/dev/null)
  local m=$(echo "$line" | jq -r .memories); local st=$(echo "$line" | jq -r .state)
  [ "$st" = "archived" ] && $S/rig/host.sh $1 workspace restore "${args[@]}" --operator h357-reset >/dev/null 2>&1
  if [ "$m" -lt "$5" ]; then $S/rig/seed.sh $1 "$3" "$4" $(( $5 - m )) "$6g$gen" > /dev/null; fi
}
fix a alpha alpha - 5 Aalpha; fix a beta beta - 4 Abeta; fix a alpha-2 alpha-2 - 3 Aalpha2; fix a Alpha Alpha - 2 AAlpha
fix a P/alpha alpha $S/p/alpha 6 APalpha; fix a P/beta beta $S/p/beta 7 APbeta; fix a P/plain plain $S/p/plain 8 APplain
fix b alpha alpha - 9 Balpha; fix b P/alpha alpha $S/p/alpha 10 BPalpha; fix c alpha alpha - 11 Calpha; fix c P/alpha alpha $S/p/alpha 12 CPalpha
$S/rig/census.sh
