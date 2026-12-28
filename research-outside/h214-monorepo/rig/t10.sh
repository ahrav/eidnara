#!/bin/bash
# One budget for eight packages: 160 statements that name their package (20 of web-ui first, then 20 each of six
# other packages and of the repository), typed at the root in Pi; then what a session in packages/web-ui is given.
. /home/tsw/research/outside/rig/drv.sh
SAYWAIT=0.3
stamp "rig: t10 begins: 160 statements typed at the root in Pi, each naming its package (rig/budget-sentences.tsv), web-ui's 20 first"
popen pk $W
n=0
while IFS=$'\t' read -r id text; do
  n=$((n+1))
  say pk t10-$id "$text" > /dev/null
  if [ $((n % 40)) -eq 0 ]; then pclose pk; sleep 2; popen pk $W; fi
done < $R/rig/budget-sentences.tsv
pclose pk 2>/dev/null
stamp "rig: t10 the 160 are typed"
settle 240
echo "t10 lay done $(date -u +%T)"
