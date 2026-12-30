#!/bin/bash
# Seat h312: the second half of the README's way for a Pi session whose messages still wait, typed at Pi's terminal in a tmux pane:
# Pi opened in the project, /resume, the session's name, Ctrl+D, Enter, Escape, /eidnara-forget, Enter on the first of its list, yes.
# bash forget2.sh <person> <nn> <label>
S=/data/tsw/tmp/h312.uuFAAx
p=$1; nn=$2; label=$3
T="tmux -L h312-$p"; R=$S/out/cells/$p-$label.screens.txt
shot() { echo "=== $1 $(date -u +%T)" >> $R; $T capture-pane -p -t f$nn | grep -v '^\s*$' | tail -n 22 >> $R; }
$T -f /dev/null new-session -d -s f$nn -x 180 -y 50 bash -c "source $S/rig/env.sh $p; cd \$HOME/work/shop && exec pi --model amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"
sleep 7; shot "Pi opened in the project"
$T send-keys -t f$nn -l "/resume"; sleep 0.8; $T send-keys -t f$nn Enter; sleep 1.5
$T send-keys -t f$nn -l "cell$nn"; sleep 1.2; shot "/resume, the name typed"
$T send-keys -t f$nn C-d; sleep 1.2; $T send-keys -t f$nn Enter; sleep 1.5; shot "Ctrl+D, Enter"
$T send-keys -t f$nn Escape; sleep 1
$T send-keys -t f$nn -l "/eidnara-forget"; sleep 0.8; $T send-keys -t f$nn Enter; sleep 3; shot "/eidnara-forget"
$T send-keys -t f$nn Enter; sleep 2; shot "Enter on the first of the list"
$T send-keys -t f$nn -l "yes"; sleep 0.8; $T send-keys -t f$nn Enter; sleep 3; shot "yes"
$T send-keys -t f$nn C-d; sleep 1; $T send-keys -t f$nn C-d; sleep 1
echo "FORGET-SECOND-HALF $p $label $(date -u +%T)"
