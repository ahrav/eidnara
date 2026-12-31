#!/bin/bash
# h464 rig (after h415's sum.sh): one line a road from a case's scan: files under the data root / rows / requests of
# Eidnara's own models (every caller but the harness's conversation and its title) / requests of the conversation
S=/data/tsw/tmp/h464.uaNOgB
for C in "$@"; do
  F=$S/run/$C.scan
  [ -f "$F" ] || { echo "$C: no scan"; continue; }
  echo "$C (tool calls run: $(grep -a 'tool calls run' "$F" | sed 's/.*: //'))"
  for T in $(grep '^TEXT ' "$F" | cut -d' ' -f2); do
    blk=$(awk -v t="TEXT $T" '$0==t{on=1;next} /^TEXT /{on=0} on' "$F")
    files=$(echo "$blk" | grep "files under the data root" | sed 's/.*: //' | tr ' ' '\n' | grep -c -v '^NONE$\|^$')
    rows=$(echo "$blk" | grep "rows with" | sed 's/.*: //')
    where=$(echo "$blk" | grep 'row(s)' | sed 's/^ *//; s|context/store.db ||; s/: /=/; s/ row(s)//' | tr '\n' ' ')
    own=$(echo "$blk" | awk '/model requests:/{on=1;next} on' | grep -v 'You are OpenCode\|running inside pi\|title generator' | grep ' x ' | awk '{s+=$1} END{print s+0}')
    ownwho=$(echo "$blk" | awk '/model requests:/{on=1;next} on' | grep -v 'You are OpenCode\|running inside pi\|title generator' | grep ' x ' | awk '{print $1 "x" $3}' | tr '\n' ' ')
    conv=$(echo "$blk" | awk '/model requests:/{on=1;next} on' | grep 'You are OpenCode\|running inside pi' | awk '{s+=$1} END{print s+0}')
    hown=$(echo "$blk" | grep "harness's own store" | sed 's/.*: //')
    echo "  ${T: -1} $T | files=$files rows=${rows:-?} [$where] | own-model-requests=$own [$ownwho] | conversation-requests=$conv | harness-own-files=$hown"
  done
done
