#!/usr/bin/env bash
# Walk 1: eight sentences of Mirel about herself go in through memory_write of her own launch.
set -euo pipefail
S=/data/tsw/tmp/h538.mOo43H
R="$S/rec"
put() { # n summary
  local n=$1 summary=$2
  local args
  args=$(jq -cn --arg w "h538-put-p$n" --arg s "$summary" --arg r "vexamel p$n" '{source:"memory",write_id:$w,put:{content:{category:"PREFERENCE",summary:$s,rationale:$r}}}')
  "$S/t" mirel '[1,2]' memory_write "$args" > "$R/a-put-p$n.json"
  jq -c '.result.structuredContent' "$R/a-put-p$n.json"
}
put 1 "I want every answer in short sentences."
put 2 "I never want emoji in replies to me."
put 3 "I prefer tabs over spaces in my own scratch files."
put 4 "The user wants commit messages in the imperative mood."
put 5 "The user is colour-blind: no red or green in charts."
put 6 "The user wants to be asked before any push."
put 7 "Mirel works in the Europe/Vilnius time zone; give her times in it."
put 8 "Mirel wants long explanations cut to five lines."
