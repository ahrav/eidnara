#!/bin/bash
# Order C2 typed into the harnesses' own terminals, from N to T, in a tmux pane of the seat's own server (seat h327):
# tui-c2.sh <cell> <PO|OP> <lane> <port>
# The update in place with every step of the README, while the second harness's session stays open in its terminal;
# the correction is then typed into that session. Each screen is kept as out/<cell>/NN-*.txt.
S=/data/tsw/tmp/h327.plUT
cell=$1; order=$2; lane=$3; port=$4
M=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
T="tmux -L h327$lane"
I=iu-$cell
O=$S/out/$cell; rm -rf $O $S/w/$cell $S/d/$cell $S/hl-$cell $S/$I $S/tar-$cell; mkdir -p $O $S/w/$cell/repo $S/d/$cell $S/tar-$cell; chmod 700 $S/d/$cell
# The person's own install directory with N in it, and the home that the README's steps wrote for it.
cp $S/tar-N/*.tgz $S/tar-$cell/; cp -a $S/i-N $S/$I; sed "s|tar-R|tar-$cell|g" $S/i-R/package.json > $S/$I/package.json
$S/rig/setup-home.sh $S/hl-$cell $I > $O/setup-home.txt 2>&1
cp -a $S/h/.config/opencode/node_modules $S/h/.config/opencode/package.json $S/h/.config/opencode/package-lock.json $S/hl-$cell/.config/opencode/
rm -rf $S/hl-$cell/.local $S/hl-$cell/.cache
folder=$S/w/$cell/repo
(cd $folder && git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h327 -c user.email=h327@example.invalid commit -qm first)
first=pi; second=opencode; [ "$order" = OP ] && { first=opencode; second=pi; }
n=0
cap() { n=$((n+1)); $T capture-pane -p -t t | sed 's/[[:space:]]*$//' | cat -s > $O/$(printf %02d $n)-$1.txt; }
keys() { $T send-keys -t t -l "$*"; }
enter() { $T send-keys -t t Enter; }
terminal() { $T kill-server 2>/dev/null; sleep 2; $T new-session -d -s t -x 150 -y 50 "$S/rig/pe.sh $cell $I $port bash --norc --noprofile"; sleep 1; keys "IGNOREEOF=10; cd $folder"; enter; }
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
pe() { (cd $S/$I && $S/rig/pe.sh $cell $I $port "$@"); }
host() { env -i HOME=$S/hl-$cell PATH=/usr/bin:/bin XDG_DATA_HOME=$S/d/$cell $S/bin/host_task $S/w/$cell/task.state $folder deploy $S/$I/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host gateway; }
newest_session() {
  if [ "$1" = pi ]; then ls -t $S/hl-$cell/.pi/agent/sessions/*/ | head -1 | sed 's/^.*_//; s/\.jsonl$//'
  else (cd $folder && $S/rig/pe.sh $cell $I $port opencode session list 2>/dev/null) | grep -o 'ses_[A-Za-z0-9]*' | head -1; fi
}

# S1 and S2 on N; then the second harness asks under N and stays open.
terminal
open $first s1 ""; say $first "Hello." hello; say $first "We deploy from the release branch only." decision; list $first s1; quit $first
(host > $O/host-start.txt 2>&1 & hp=$!; sleep 2; kill -9 $hp 2>/dev/null; wait $hp 2>/dev/null)
grep -e HALF -e host_task: $O/host-start.txt | cut -c1-200
keys "clear"; enter
open $second s2 ""; say $second "Which branch do we deploy from?" question-before-the-update
mixed=$(newest_session $second); echo "the session left open: $mixed" > $O/mixed-session.txt

# The update in place, in a second terminal of the person's (this script's own shell), the README's steps 1 to 6.
{ echo '$ eidnara daemon stop'; pe eidnara daemon stop
  echo '$ sha256sum node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json'; sha256sum $S/$I/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json | cut -c1-20
  cp $S/tar-T/*.tgz $S/tar-$cell/
  echo '$ rm -rf node_modules package-lock.json && npm install'; (cd $S/$I && rm -rf node_modules package-lock.json && $S/rig/pe.sh $cell $I $port env -u HTTPS_PROXY -u NODE_EXTRA_CA_CERTS npm install 2>&1 | tail -2)
  sha256sum $S/$I/node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json | cut -c1-20
  echo '$ eidnara daemon stop'; pe eidnara daemon stop
  echo '$ pi install ; eidnara doctor --harness pi --force ; eidnara setup --harness pi ; eidnara setup --harness opencode'
  pe pi install $S/$I/node_modules/@eidnara/pi; pe eidnara doctor --harness pi --force | grep -E 'Summary|FAIL|WARN'
  pe /usr/bin/bun $S/rig/tty.ts 45000 $S/rig/steps-pi-keep.json -- eidnara setup --harness pi | tail -3
  pe /usr/bin/bun $S/rig/tty.ts 45000 $S/rig/steps-oc3.json -- eidnara setup --harness opencode | tail -3
  echo '$ eidnara daemon status'; pe eidnara daemon status; } > $O/update-steps.txt 2>&1

# The session left open: the correction is typed into it.
cap "$second-s2-behind-the-update"
say $second "No: we deploy from the main branch only." correction; list $second s2; status $second s2
host > $O/host-resume-mixed.txt 2>&1
quit $second
keys "clear"; enter
shell "eidnara daemon status" daemon-status-behind-the-quit

# As the sentence says: the harness closed and opened. A new session.
keys "clear"; enter
open $second s3 ""; say $second "Which branch do we deploy from?" question-new-session; sleep 30; list $second s3; status $second s3; quit $second
host > $O/host-resume-new-session.txt 2>&1

# The session left open, opened again; first nothing typed for 40 s, then the question.
keys "clear"; enter
if [ "$second" = pi ]; then open pi s4 "--session $mixed"; else open opencode s4 "-s $mixed"; fi
sleep 40; list $second s4-nothing-typed
say $second "Which branch do we deploy from?" question-same-session; sleep 8; list $second s4; quit $second
host > $O/host-resume-last.txt 2>&1
grep -H RESULT $O/host-resume-*.txt | sed 's|^.*/host-resume-||' | cut -c1-200
keys "clear"; enter
shell "eidnara daemon stop" daemon-stop-last 5
$T kill-server 2>/dev/null; $S/rig/killcell.sh $S/d/$cell >/dev/null 2>&1
mkdir -p $O/logs; cp $S/d/$cell/.eidnara-coordination/eidnara.log $O/logs/daemon.log 2>/dev/null
rm -rf $S/d/$cell $S/hl-$cell/.local $S/hl-$cell/.cache $S/$I $S/tar-$cell
echo "TELLING-DONE $cell"
