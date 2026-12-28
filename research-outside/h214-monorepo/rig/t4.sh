#!/bin/bash
# Task 4, one more road in Pi, by the README's Configuration: "principal" (a person's name) used as a package's name.
# A user file of its own for each package (XDG_CONFIG_HOME), one daemon, one data home.
. /home/tsw/research/outside/rig/drv.sh
SAYWAIT=2
out=$R/runs/t4-principal-as-package.txt; : > $out
for p in ingest web-ui; do
  mkdir -p $H/.config-$p/eidnara
  jq --arg p "$p" '. + {principal: $p}' $H/.config/eidnara/eidnara.jsonc > $H/.config-$p/eidnara/eidnara.jsonc
done
stamp "rig: two more user files, ~/.config-ingest/eidnara/eidnara.jsonc with \"principal\": \"ingest\" and ~/.config-web-ui/eidnara/eidnara.jsonc with \"principal\": \"web-ui\""
# popenc <pane> <dir> <config home or empty>
popenc() { local p=$1 d=$2 c=$3 pre=""; [ -n "$c" ] && pre="XDG_CONFIG_HOME=$c "; stamp "$p opened: (in ${d#$H/}) ${pre}pi --model $MODEL"; tm new-session -d -s "$p" -x 160 -y 50 -c "$d"; sleep 0.3; tm send-keys -t "$p" "${pre}pi --model $MODEL" Enter; sleep 8; }
popenc pk $W ""
say pk t4-pi-root-p20 "Every script in this repository is run through make and never by hand."
pclose pk
popenc pk $W/packages/ingest $H/.config-ingest
say pk t4-pi-ingest-named-p18 "Readers in this package take a path and never an open file."
cmd pk t4-pi-ingest-named-status "/eidnara-status" 5
tm send-keys -t pk Escape; sleep 1
pclose pk
popenc pk $W/packages/web-ui $H/.config-web-ui
say pk t4-pi-webui-named-p19 "Hooks in this package live in src/hooks and start with the word use."
pclose pk
sleep 6
for row in "ingest $H/.config-ingest" "web-ui $H/.config-web-ui" "api-client "; do
  set -- $row
  popenc pk $W/packages/$1 "$2"
  say pk t4-pi-$1-check "What do you know about the conventions of this place."
  echo "pi packages/$1 (user file: ${2:-the person's own, no name}) seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
  [ "$1" = "ingest" ] && { cmd pk t4-pi-ingest-named-list "/eidnara-memory-mark list" 4; }
  pclose pk
done
popenc pk $W ""
say pk t4-pi-root-check "What do you know about the conventions of this place."
echo "pi root (no name) seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
cmd pk t4-pi-root-list "/eidnara-memory-mark list" 4
pclose pk
cat $out
echo "t4 done $(date -u +%T)"
