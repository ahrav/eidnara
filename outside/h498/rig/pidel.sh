#!/bin/bash
# Seat h498 (after seat h303's pidelete.sh): one Pi session deleted in Pi as the README words it: /resume, choose, Ctrl+D, confirm.
# bash pidel.sh <person> <downs> <label>   (no /eidnara-forget here: that is a step of its own)
S=/data/tsw/tmp/h498.fuS1du
p=$1; downs=$2; label=$3
keys=""; for i in $(seq 1 $downs); do keys="$keys<DOWN>"; done
if [ "$downs" = "0" ]; then
  printf '[{"after":"/ commands","send":"/resume"},{"after":"/resume","send":"<ENTER>"},{"after":"ctrl+d delete","send":"<CTRL-D>"},{"after":"Delete session?","send":"<ENTER>"},{"after":"","send":"<ESC>"}]\n' > $S/t/pidel-$p-$label.json
else
  printf '[{"after":"/ commands","send":"/resume"},{"after":"/resume","send":"<ENTER>"},{"after":"ctrl+d delete","send":"%s"},{"after":"","send":"<CTRL-D>"},{"after":"Delete session?","send":"<ENTER>"},{"after":"","send":"<ESC>"}]\n' "$keys" > $S/t/pidel-$p-$label.json
fi
echo pidel-$label > $S/peer-$p/cell
source $S/rig/env.sh $p
cd $HOME/work/shop
ls $HOME/.pi/agent/sessions/*/ > $S/out/pidel-$p-$label.before.txt
timeout 70 /usr/bin/bun $S/rig/tty.ts 22000 $S/t/pidel-$p-$label.json -- pi --model amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0 > $S/out/pidel-$p-$label.screen.txt 2>&1
ls $HOME/.pi/agent/sessions/*/ > $S/out/pidel-$p-$label.after.txt
echo "gone in Pi: $(comm -23 $S/out/pidel-$p-$label.before.txt $S/out/pidel-$p-$label.after.txt | tr '\n' ' ')"
