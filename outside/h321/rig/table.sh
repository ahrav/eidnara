#!/bin/bash
# Seat h321: one person's table, a row a place. bash table.sh <person>
S=/data/tsw/tmp/h321.B1pic7
p=$1
places="none datahome datahome775 eidnara context kernel artifacts run coordination tmp project home install"
abbr() { cat; }
echo "| place | \`status\` before | the start says | list: project | typed rule taken | search | fold at turn | list: project | \`status\` | list: neighbour |"
echo "|---|---|---|---|---|---|---|---|---|---|"
for pl in $places; do
  r=$(bash /home/tsw/research/outside/rig/row.sh "$p" "$pl" | abbr)
  f() { printf '%s' "$r" | tr '|' '\n' | sed -n "s/^ *$1=//p" | head -n 1 | sed 's/ *$//'; }
  echo "| $pl | $(f status0) | $(f told | cut -c1-60) | $(f shop0) | $(f rule) | $(f search) | $(f fold) | $(f shop1) | $(f status1) | $(f depot1) |"
done
echo
echo "| place | archive: \`cp -a\` of \`context\` | deletion: \`delete-memory\` | then project / neighbour | restore, then project / neighbour | update: npm | then rule taken, project / neighbour | \`status\` at the end | \`stop\`, then \`status\` |"
echo "|---|---|---|---|---|---|---|---|---|"
for pl in $places; do
  r=$(bash /home/tsw/research/outside/rig/row.sh "$p" "$pl" | abbr)
  f() { printf '%s' "$r" | tr '|' '\n' | sed -n "s/^ *$1=//p" | head -n 1 | sed 's/ *$//'; }
  echo "| $pl | $(f copy) | $(f delete) | $(f shopD) / $(f depotD) | $(f shopR) / $(f depotR) | $(f npm) | $(f ruleU), $(f shopU) / $(f depotU) | $(f end) | $(f stop) |"
done
