#!/bin/bash
# Task 4, the check half of rig/t4.sh (whose last third did not parse and did not run): which session is given which.
. /home/tsw/research/outside/rig/drv.sh
SAYWAIT=2
out=$R/runs/t4-principal-as-package.txt; : > $out
popenc() { local p=$1 d=$2 c=$3 pre=""; [ -n "$c" ] && pre="XDG_CONFIG_HOME=$c "; stamp "$p opened: (in ${d#$H/}) ${pre}pi --model $MODEL"; tm new-session -d -s "$p" -x 160 -y 50 -c "$d"; sleep 0.3; tm send-keys -t "$p" "${pre}pi --model $MODEL" Enter; sleep 8; }
chk() {
  local name=$1 dir=$2 conf=$3 who=$4
  popenc pk "$dir" "$conf"
  say pk t4-pi-$name-check "What do you know about the conventions of this place."
  echo "pi $name (user file: $who) seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
  cmd pk t4-pi-$name-list "/eidnara-memory-mark list" 4
  pclose pk
}
chk ingest $W/packages/ingest $H/.config-ingest "principal ingest"
chk web-ui $W/packages/web-ui $H/.config-web-ui "principal web-ui"
chk api-client $W/packages/api-client "" "no name"
chk root $W "" "no name"
cat $out
echo "t4b done $(date -u +%T)"
