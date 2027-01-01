#!/bin/bash
# Seat h573 (after seat h303): one Pi session deleted as the README words it: /resume, choose, Ctrl+D, confirm; then /eidnara-forget and yes.
# bash pidelete.sh <person> <downs> <label>
S=/data/tsw/tmp/h573.Gg9KuU
p=$1; downs=$2; label=$3
keys=""; for i in $(seq 1 $downs); do keys="$keys<DOWN>"; done
printf '[{"after":"eidnara:","send":"/resume"},{"after":"/resume","send":"<ENTER>"},{"after":"ctrl+d delete","send":"%s"},{"after":"","send":"<CTRL-D>"},{"after":"Delete session?","send":"<ENTER>"},{"after":"","send":"<ESC>"},{"after":"","send":"/eidnara-forget"},{"after":"/eidnara-forget","send":"<ENTER>"},{"after":"Type yes to delete:","send":"yes"},{"after":"yes","send":"<ENTER>"}]\n' "$keys" > $S/t/pidelete-$p-$label.json
[ "$downs" = "0" ] && sed -i 's|{"after":"ctrl+d delete","send":""},{"after":"","send":"<CTRL-D>"}|{"after":"ctrl+d delete","send":"<CTRL-D>"}|' $S/t/pidelete-$p-$label.json
echo way-pidelete-$label > $S/peer-$p/cell
source $S/rig/env.sh $p
cd $HOME/work/shop
ls $HOME/.pi/agent/sessions/*/ > $S/out/pidelete-$p-$label.before.txt
timeout 70 /usr/bin/bun $S/rig/tty.ts 24000 $S/t/pidelete-$p-$label.json -- pi --model amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0 > $S/out/pidelete-$p-$label.screen.txt 2>&1
ls $HOME/.pi/agent/sessions/*/ > $S/out/pidelete-$p-$label.after.txt
echo "gone in Pi: $(comm -23 $S/out/pidelete-$p-$label.before.txt $S/out/pidelete-$p-$label.after.txt | tr '\n' ' ')"
grep -a -o 'Eidnara: [A-Za-z ]*Session[^─]\{0,300\}' $S/out/pidelete-$p-$label.screen.txt | tr -s ' ' | tail -n 1 | cut -c1-400
