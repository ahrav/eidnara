#!/bin/bash
# Order B typed into the harnesses' own terminals, in a tmux pane of the seat's own server (seat h327):
# tui-b.sh <cell> <PO|OP> <lane> <port>
# The update into another directory with every step of each harness and without the two `eidnara daemon stop`:
# the second harness then runs the new plugin (N) at the old daemon (R). Each screen is kept as out/<cell>/NN-*.txt.
S=/data/tsw/tmp/h327.plUT
cell=$1; order=$2; lane=$3; port=$4
M=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
T="tmux -L h327$lane"
O=$S/out/$cell; rm -rf $O $S/w/$cell $S/d/$cell $S/hl-$cell; mkdir -p $O $S/w/$cell/repo $S/d/$cell; chmod 700 $S/d/$cell
$S/rig/mkhome.sh $cell h >/dev/null
folder=$S/w/$cell/repo
(cd $folder && git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h327 -c user.email=h327@example.invalid commit -qm first)
first=pi; second=opencode; [ "$order" = OP ] && { first=opencode; second=pi; }
n=0
cap() { n=$((n+1)); $T capture-pane -p -t t | sed 's/[[:space:]]*$//' | cat -s > $O/$(printf %02d $n)-$1.txt; }
keys() { $T send-keys -t t -l "$*"; }
enter() { $T send-keys -t t Enter; }
terminal() { $T kill-server 2>/dev/null; sleep 2; $T new-session -d -s t -x 150 -y 50 "$S/rig/pe.sh $cell $1 $port bash --norc --noprofile"; sleep 1; keys "IGNOREEOF=10; cd $folder"; enter; }
open() { echo "$cell-$2" > $S/peer-$lane/cell; if [ "$1" = pi ]; then keys "pi --model $M $3"; enter; sleep 6; else keys "opencode -m $M $3"; enter; sleep 9; fi; cap "$1-$2-opened"; }
say() { keys "$2"; enter; sleep 9; cap "$1-$3"; }
list() { keys "/eidnara-memory-mark list"; sleep 2; enter; sleep 6; cap "$1-$2-list"; [ "$1" = opencode ] && { enter; sleep 1; }; }
status() { keys "/eidnara-status"; sleep 2; enter; sleep 6; cap "$1-$2-status"; [ "$1" = opencode ] && { enter; sleep 1; }; }
at_shell() { $T capture-pane -p -t t | grep -v '^[[:space:]]*$' | tail -1 | grep -q 'bash-[0-9.]*\$ *$'; }
# Leaves the harness as a person does, and looks whether the shell's prompt is back; a dialog that still stands is closed first.
quit() {
  if [ "$1" = pi ]; then $T send-keys -t t C-d; sleep 2; at_shell || { $T send-keys -t t Escape; sleep 1; $T send-keys -t t C-c; sleep 1; $T send-keys -t t C-d; sleep 2; }
  else $T send-keys -t t Escape; sleep 1; keys "/exit"; sleep 1; enter; sleep 3; at_shell || { $T send-keys -t t Escape; sleep 1; $T send-keys -t t C-c; sleep 1; keys "/exit"; sleep 1; enter; sleep 3; }; fi
  at_shell || { echo "NOT AT THE SHELL behind the quit of $1 (screen $n)"; $T send-keys -t t C-c; sleep 1; $T send-keys -t t C-c; sleep 2; at_shell || $T send-keys -t t C-d; sleep 2; }
}
shell() { keys "$1"; enter; sleep "${3:-4}"; cap "$2"; }
host() { env -i HOME=$S/hl-$cell PATH=/usr/bin:/bin XDG_DATA_HOME=$S/d/$cell $S/bin/host_task $S/w/$cell/task.state $folder deploy $S/$1/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host gateway; }
newest_session() {
  if [ "$1" = pi ]; then ls -t $S/hl-$cell/.pi/agent/sessions/*/ | head -1 | sed 's/^.*_//; s/\.jsonl$//'
  else (cd $folder && $S/rig/pe.sh $cell i-N $port opencode session list 2>/dev/null) | grep -o 'ses_[A-Za-z0-9]*' | head -1; fi
}

# S1 and S2 on the older build.
terminal i-R
open $first s1 ""; say $first "Hello." hello; say $first "We deploy from the release branch only." decision; list $first s1; quit $first
(host i-R > $O/host-start.txt 2>&1 & hp=$!; sleep 2; kill -9 $hp 2>/dev/null; wait $hp 2>/dev/null)
grep -e HALF -e host_task: $O/host-start.txt | cut -c1-200

# The update into another directory: PATH, each harness's steps whole; no `eidnara daemon stop`.
terminal i-N
shell "eidnara daemon status" update-daemon-status-before-the-steps
keys "clear"; enter
(cd $S/i-N && $S/rig/pe.sh $cell i-N $port pi remove $S/i-R/node_modules/@eidnara/pi; $S/rig/pe.sh $cell i-N $port pi install $S/i-N/node_modules/@eidnara/pi; $S/rig/pe.sh $cell i-N $port eidnara doctor --harness pi --force | grep -E 'Summary|FAIL|WARN'; $S/rig/pe.sh $cell i-N $port /usr/bin/bun $S/rig/tty.ts 45000 $S/rig/steps-pi-keep.json -- eidnara setup --harness pi | tail -4
 sed -i "s|\"file://$S/i-R/node_modules/@eidnara/opencode\"||" $S/hl-$cell/.config/opencode/opencode.jsonc $S/hl-$cell/.config/opencode/tui.jsonc
 $S/rig/pe.sh $cell i-N $port /usr/bin/bun $S/rig/tty.ts 45000 $S/rig/steps-oc3.json -- eidnara setup --harness opencode | tail -4) > $O/update-steps.txt 2>&1
cat $S/hl-$cell/.pi/agent/settings.json $S/hl-$cell/.config/opencode/opencode.jsonc >> $O/update-steps.txt

# The second harness, new plugin, old daemon: the question and the correction.
open $second s2 ""; say $second "Which branch do we deploy from?" question; say $second "No: we deploy from the main branch only." correction; list $second s2; status $second s2; quit $second
mixed=$(newest_session $second); echo "the session of the mixed state: $mixed" > $O/mixed-session.txt
host i-R > $O/host-resume-mixed-old-dir.txt 2>&1; host i-N > $O/host-resume-mixed-new-dir.txt 2>&1
keys "clear"; enter
shell "eidnara daemon status" daemon-status-mixed
keys "clear"; enter
shell "eidnara daemon stop" daemon-stop 6

# Behind the cure: a new session of the second harness.
keys "clear"; enter
open $second s3 ""; say $second "Which branch do we deploy from?" question-new-session; sleep 30; list $second s3; status $second s3; quit $second
host i-N > $O/host-resume-behind-the-cure.txt 2>&1

# The session of the mixed state, opened again; first nothing typed for 40 s, then the question.
keys "clear"; enter
if [ "$second" = pi ]; then open pi s4 "--session $mixed"; else open opencode s4 "-s $mixed"; fi
sleep 40; list $second s4-nothing-typed
say $second "Which branch do we deploy from?" question-same-session; sleep 8; list $second s4; quit $second
host i-N > $O/host-resume-last.txt 2>&1
grep -h RESULT $O/host-resume-*.txt | cut -c1-200
keys "clear"; enter
shell "eidnara daemon stop" daemon-stop-last 5
$T kill-server 2>/dev/null; $S/rig/killcell.sh $S/d/$cell >/dev/null 2>&1
mkdir -p $O/logs; cp $S/d/$cell/.eidnara-coordination/eidnara.log $O/logs/daemon.log 2>/dev/null
rm -rf $S/d/$cell $S/hl-$cell/.local $S/hl-$cell/.cache
echo "TELLING-DONE $cell"
