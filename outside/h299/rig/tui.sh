#!/bin/bash
# Seat h299: two tellings typed into OpenCode's own terminal in a tmux pane, a screen a step: tui.sh <cell> <port> <unreadable|reopened> [install]
# unreadable: the user file names "{env:EIDNARA_WHO}" and the shell has no value for it.
# reopened:   a session with no name, then the name alice in the file, OpenCode opened again on the same session (-c).
S=/data/tsw/tmp/h299.VbNU
cell=$1; port=$2; kind=$3; install=${4:-i}
M=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
T="tmux -L h299$cell"
O=$S/out-tui/$cell; rm -rf $O $S/hl-$cell $S/w/$cell $S/d/$cell $S/peer-$cell; mkdir -p $O $S/w/$cell/proj $S/d/$cell $S/hl-$cell $S/t/$cell; chmod 700 $S/d/$cell
cp -a $S/h/.config $S/h/.pi $S/hl-$cell/; rm -rf $S/hl-$cell/.pi/agent/sessions
[ "$install" != i ] && sed -i "s|/i/node_modules/|/$install/node_modules/|g" $S/hl-$cell/.pi/agent/settings.json $S/hl-$cell/.config/opencode/opencode.jsonc
folder=$S/w/$cell/proj
(cd $folder && git init -q -b main . && echo '# walk' > README.md && git add -A && git -c user.name=h299 -c user.email=h299@example.invalid commit -qm first)
/usr/bin/bun $S/rig/peer.ts $S/peer-$cell $port > $S/peer-$cell.out 2>&1 &
echo $! > $S/peer-$cell.pid
for i in 1 2 3 4 5 6 7 8 9 10; do [ -f $S/peer-$cell/ready ] && break; sleep 1; done
file=$S/hl-$cell/.config/eidnara/eidnara.jsonc
write() { printf '{\n  "history_summarizer": { "model": "%s" },\n  "memory": { "pasted_text": { "enabled": false } },\n  "context_researcher": { "disable": true }%s\n}\n' "$M" "$1" > $file; }
n=0
cap() { n=$((n+1)); $T capture-pane -p -t t | sed 's/[[:space:]]*$//' | cat -s > $O/$(printf %02d $n)-$1.txt; }
keys() { $T send-keys -t t -l "$*"; }
enter() { $T send-keys -t t Enter; }
# waits until the screen holds the text, at most the given seconds
seen() { for i in $(seq 1 $2); do $T capture-pane -p -t t | grep -q -- "$1" && return 0; sleep 1; done; echo "not seen in $2 s: $1"; return 1; }
quit() { keys "/exit"; sleep 1; enter; sleep 4; }
$T kill-server 2>/dev/null
$T new-session -d -s t -x 160 -y 50 "env -i HOME=$S/hl-$cell PATH=/opt/node/line-24/bin:$S/$install/node_modules/.bin:$S/g/bin:/usr/local/bin:/usr/bin:/bin TERM=xterm-256color LANG=C.UTF-8 TMPDIR=$S/t/$cell XDG_DATA_HOME=$S/d/$cell AWS_ACCESS_KEY_ID=AKIDH299SCRIPTEDONLY AWS_SECRET_ACCESS_KEY=h299/scripted+only/secret AWS_REGION=us-east-1 HTTPS_PROXY=http://127.0.0.1:$port NODE_EXTRA_CA_CERTS=$S/peer-$cell/cert.pem bash --norc --noprofile"
sleep 1; keys "cd $folder"; enter
if [ "$kind" = unreadable ]; then
  write ',
  "principal": "{env:EIDNARA_WHO}"'
  echo "$cell-1" > $S/peer-$cell/cell
  keys "opencode -m $M"; enter; seen "Ask anything" 90; sleep 6; cap open
  keys "We always keep the zqwalk rule zqt1 in mind."; sleep 1; enter; seen "Noted" 60; sleep 8; cap rule
  keys "/eidnara-status"; sleep 2; enter; sleep 6; cap status; enter; sleep 1
  quit
else
  write ''
  echo "$cell-1" > $S/peer-$cell/cell
  keys "opencode -m $M"; enter; seen "Ask anything" 90; sleep 6; cap open-no-name
  keys "We always keep the zqwalk rule zqt1 in mind."; sleep 1; enter; seen "Noted" 60; sleep 10; cap rule-no-name
  quit
  keys "eidnara daemon stop"; enter; sleep 5
  write ',
  "principal": "alice"'
  echo "$cell-2" > $S/peer-$cell/cell
  keys "clear"; enter; sleep 1; keys "opencode -m $M -c"; enter; seen "zqt1" 90; sleep 8; cap reopened-under-alice
  keys "We always keep the zqwalk rule zqt2 in mind."; sleep 1; enter; seen "zqt2 in mind" 30; sleep 12; cap rule-under-alice
  sleep 10; cap later
  keys "/eidnara-status"; sleep 2; enter; sleep 6; cap status; enter; sleep 1
  quit
fi
keys "eidnara daemon stop"; enter; sleep 5; cap end
$T kill-server 2>/dev/null
kill "$(cat $S/peer-$cell.pid)" 2>/dev/null
/usr/bin/bun $S/rig/scan.ts $S/d/$cell alice,bob zqt1 zqt2 > $O/stores.json 2>&1
rm -rf $S/d/$cell $S/hl-$cell/.local $S/hl-$cell/.cache
echo "TELLING-DONE $cell $(date -u +%T)"
