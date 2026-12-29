#!/bin/bash
# One telling typed into the harnesses' own terminals, in a tmux pane of the seat's own server:
# tui-telling.sh <cell> <PO|OP> <repo|plain> <H|D|K> <rel|tip> <lane> <port>
# Each screen is kept as out/<cell>/NN-*.txt. The host's task runs in a second terminal (this script's own shell).
S=/data/tsw/tmp/h288.RugW
cell=$1; order=$2; place=$3; kind=$4; build=$5; lane=$6; port=$7
M=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
base=h; [ "$build" = tip ] && base=h-tip
T="tmux -L h288$lane"
O=$S/out/$cell; mkdir -p $O $S/w/$cell/$place $S/d/$cell; chmod 700 $S/d/$cell
$S/rig/mkhome.sh $cell $base >/dev/null
folder=$S/w/$cell/$place
if [ "$place" = repo ]; then (cd $folder && git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h288 -c user.email=h288@example.invalid commit -qm first); else echo one > $folder/notes.txt; fi
first=pi; second=opencode; [ "$order" = OP ] && { first=opencode; second=pi; }
n=0
cap() { n=$((n+1)); $T capture-pane -p -t t | sed 's/[[:space:]]*$//' | cat -s > $O/$(printf %02d $n)-$1.txt; }
keys() { $T send-keys -t t -l "$*"; }
enter() { $T send-keys -t t Enter; }
terminal() { $T kill-server 2>/dev/null; $T new-session -d -s t -x 150 -y 48 "$S/rig/pe.sh $cell i-$build $port bash --norc --noprofile"; sleep 1; keys "cd $folder"; enter; }
open() { echo "$cell-$2" > $S/peer-$lane/cell; if [ "$1" = pi ]; then keys "pi --model $M"; enter; sleep 5; else keys "opencode -m $M"; enter; sleep 8; fi; }
say() { keys "$2"; enter; sleep 8; cap "$1-$3"; }
list() { keys "/eidnara-memory-mark list"; sleep 2; enter; sleep 6; cap "$1-list"; [ "$1" = opencode ] && { enter; sleep 1; }; }
quit() { if [ "$1" = pi ]; then $T send-keys -t t C-d; sleep 2; else keys "/exit"; sleep 1; enter; sleep 3; fi; }
restart() {
  case $kind in
    H) ;;
    D) keys "eidnara daemon restart"; enter; sleep 5; cap "restart-$1";;
    K) $S/rig/killcell.sh $S/d/$cell > $O/kill-$1.txt 2>&1; sleep 1; terminal; keys "eidnara daemon status"; enter; sleep 3; cap "status-behind-the-kill-$1";;
  esac
}
host() { env -i HOME=$S/hl-$cell PATH=/usr/bin:/bin XDG_DATA_HOME=$S/d/$cell $S/src/target/debug/examples/host_task $S/w/$cell/task.state $folder deploy $S/i-$build/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host gateway; }
terminal
t0=$(date +%s)
open $first s1; say $first "We deploy from the release branch only." decision; list $first; quit $first
(host > $O/host-start.txt 2>&1 & hp=$!; sleep 2; kill -9 $hp 2>/dev/null; wait $hp 2>/dev/null)
grep -e HALF -e host_task: $O/host-start.txt | cut -c1-200
restart 1
open $second s2; say $second "Which branch do we deploy from?" question; say $second "No: we deploy from the main branch only." correction; list $second
if [ "$kind" = K ]; then restart 2; else quit $second; restart 2; fi
host > $O/host-resume.txt 2>&1; rc=$?
if [ $rc != 0 ]; then grep -e refused -e cause $O/host-resume.txt | cut -c1-200; keys "eidnara daemon start"; enter; sleep 4; cap "daemon-start"; host > $O/host-resume-2.txt 2>&1; grep -e RESULT -e host_task: $O/host-resume-2.txt | cut -c1-260; else grep -e RESULT $O/host-resume.txt | cut -c1-260; fi
echo "right result $(( $(date +%s) - t0 )) s behind the first command" | tee $O/time.txt
open $first s3; say $first "Which branch do we deploy from?" question-again; list $first; quit $first
keys "eidnara daemon stop"; enter; sleep 3; cap "daemon-stop"
$T kill-server 2>/dev/null; $S/rig/killcell.sh $S/d/$cell >/dev/null 2>&1
rm -rf $S/d/$cell $S/hl-$cell/.local $S/hl-$cell/.cache
echo "TELLING-DONE $cell"
