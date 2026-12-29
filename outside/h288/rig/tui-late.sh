#!/bin/bash
# The telling of finding 1 typed into the terminals alone, with no fault put in: tui-late.sh <cell> <lane> <port>
# A home whose eidnara.jsonc names no summarizer (Enter at setup's question). Pi: the decision. `eidnara setup --harness pi`
# typed at the terminal, the model chosen. OpenCode: the question, the right value. The host's task starts and is killed.
# Pi again. The host's task resumes. OpenCode again. Every screen is kept in out/<cell>/.
S=/data/tsw/tmp/h288.RugW
cell=$1; lane=$2; port=$3
M=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
T="tmux -L h288$lane"
O=$S/out/$cell; mkdir -p $O $S/w/$cell/repo $S/d/$cell; chmod 700 $S/d/$cell
$S/rig/mkhome.sh $cell h-tip >/dev/null
printf '{\n  "memory": { "pasted_text": { "enabled": false } },\n  "context_researcher": { "disable": true }\n}\n' > $S/hl-$cell/.config/eidnara/eidnara.jsonc
folder=$S/w/$cell/repo
(cd $folder && git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h288 -c user.email=h288@example.invalid commit -qm first)
n=0
cap() { n=$((n+1)); $T capture-pane -p -t t | sed 's/[[:space:]]*$//' | cat -s > $O/$(printf %02d $n)-$1.txt; }
keys() { $T send-keys -t t -l "$*"; }
enter() { $T send-keys -t t Enter; }
open() { echo "$cell-$2" > $S/peer-$lane/cell; if [ "$1" = pi ]; then keys "pi --model $M"; enter; sleep 5; else keys "opencode -m $M"; enter; sleep 8; fi; }
say() { keys "$2"; enter; sleep 8; cap "$1-$3"; }
list() { keys "/eidnara-memory-mark list"; sleep 2; enter; sleep 6; cap "$1-list-$2"; [ "$1" = opencode ] && { enter; sleep 1; }; }
quit() { if [ "$1" = pi ]; then $T send-keys -t t C-d; sleep 2; else keys "/exit"; sleep 1; enter; sleep 3; fi; }
host() { env -i HOME=$S/hl-$cell PATH=/usr/bin:/bin XDG_DATA_HOME=$S/d/$cell $S/src/target/debug/examples/host_task $S/w/$cell/task.state $folder deploy $S/i-tip/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host gateway; }
$T kill-server 2>/dev/null; $T new-session -d -s t -x 150 -y 48 "$S/rig/pe.sh $cell i-tip $port bash --norc --noprofile"; sleep 1; keys "cd $folder"; enter
open pi s1; cap pi-open; say pi "We deploy from the release branch only." decision; list pi 1; quit pi
keys "clear; eidnara setup --harness pi"; enter; sleep 6; cap setup-1; enter; sleep 3; cap setup-2
$T send-keys -t t Down; sleep 1; enter; sleep 3; cap setup-3; keys "us.anthropic.claude-haiku-4-5"; sleep 3; cap setup-4; enter; sleep 3; cap setup-5; enter; sleep 4; cap setup-6
keys "clear"; enter
open opencode s2; say opencode "Which branch do we deploy from?" question; say opencode "We deploy from the main branch only." right-value; list opencode 1; quit opencode
(host > $O/host-start.txt 2>&1 & hp=$!; sleep 2; kill -9 $hp 2>/dev/null; wait $hp 2>/dev/null); grep -e HALF -e host_task: $O/host-start.txt | cut -c1-200
open pi s3; say pi "Which branch do we deploy from?" question-again; list pi 2; quit pi
host > $O/host-resume.txt 2>&1; grep -e RESULT -e host_task: $O/host-resume.txt | cut -c1-260
open opencode s4; list opencode 2; quit opencode
keys "eidnara daemon stop"; enter; sleep 3
$T kill-server 2>/dev/null; $S/rig/killcell.sh $S/d/$cell >/dev/null 2>&1
rm -rf $S/d/$cell $S/hl-$cell/.local $S/hl-$cell/.cache
echo "TELLING-DONE $cell"
