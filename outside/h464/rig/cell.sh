#!/bin/bash
# h464 rig: one cell "files/rows/own-model requests" for a case and a road. usage: cell.sh CASE ROAD
S=/data/tsw/tmp/h464.uaNOgB
F=$S/run/$1.scan; T="zq$1$2"
blk=$(awk -v t="TEXT $T" '$0==t{on=1;next} /^TEXT /{on=0} on' "$F")
[ -z "$blk" ] && { echo -n "-"; exit; }
files=$(echo "$blk" | grep "files under the data root" | sed 's/.*: //' | tr ' ' '\n' | grep -c -v '^NONE$\|^$')
rows=$(echo "$blk" | grep "rows with" | sed 's/.*: //')
own=$(echo "$blk" | awk '/model requests:/{on=1;next} on' | grep -v 'You are OpenCode\|running inside pi\|title generator' | grep ' x ' | awk '{s+=$1} END{print s+0}')
echo -n "$files/$rows/$own"
