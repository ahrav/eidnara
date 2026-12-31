#!/bin/bash
# h415 rig: one line a case from its scan: for each marker (b the shell, f the failing shell, r the file read)
# files under the data root / rows / requests of Eidnara's own models (every caller but the harness's conversation)
S=/data/tsw/tmp/h415.82gIwn
for C in "$@"; do
  F=$S/run/$C.scan
  [ -f "$F" ] || { echo "$C: no scan"; continue; }
  out="$C"
  for m in b f r; do
    blk=$(awk -v t="TEXT zq${C}${m}" '$0==t{on=1;next} /^TEXT /{on=0} on' "$F")
    files=$(echo "$blk" | grep "files under the data root" | sed 's/.*: //' | tr ' ' '\n' | grep -c -v '^NONE$\|^$')
    rows=$(echo "$blk" | grep "rows with" | sed 's/.*: //')
    req=$(echo "$blk" | awk '/model requests:/{on=1;next} on' | grep -v 'You are OpenCode\|running inside pi\|title generator' | grep -c ' x ')
    reqn=$(echo "$blk" | awk '/model requests:/{on=1;next} on' | grep -v 'You are OpenCode\|running inside pi\|title generator' | grep ' x ' | awk '{s+=$1} END{print s+0}')
    out="$out | $m: files=$files rows=${rows:-?} own-model-requests=$reqn"
  done
  tc=$(grep -a 'tool calls run' "$F" | sed 's/.*: //')
  echo "$out | tool calls=$tc"
done
