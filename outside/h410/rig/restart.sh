#!/bin/bash
# Seat h410: the daemon's own commands on a harness with and without a copy: bash restart.sh <cell> <harness dir> <pi|opencode> <steps file>
# The README's steps, one headless run that starts the daemon, then eidnara daemon restart, status, stop, start, status, stop.
S=/data/tsw/tmp/h410.rwXr
cell=$1; bin=$2; harness=$3; steps=$4
cd $S/i
source $S/rig/person-env.sh $cell $bin 18410
echo $cell > $S/peer/cell
out=$S/out/$cell; mkdir -p $out $S/w/$cell/repo
plain() { sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' | grep -v '^[│ ]*$'; }
if [ $harness = pi ]; then pi install "$S/i/node_modules/@eidnara/pi" > $out/1-install.txt 2>&1; eidnara doctor --harness pi --force > $out/2-doctor-force.txt 2>&1; fi
/usr/bin/bun $S/rig/tty.ts 120000 $S/rig/$steps -- eidnara setup --harness $harness > $out/3-setup.txt 2>&1
cd $S/w/$cell/repo && git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h410 -c user.email=h410@example.invalid commit -qm first
if [ $harness = pi ]; then timeout 120 pi -p --model amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0 "Hello." > $out/4-headless-run.txt 2>&1; else timeout 120 opencode run --model amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0 "Hello." > $out/4-headless-run.txt 2>&1; fi
echo "exit of the headless run: $?" >> $out/4-headless-run.txt
for step in "5 daemon status" "6 daemon restart" "7 daemon status" "8 daemon stop" "9 daemon start" "10 daemon status" "11 daemon stop"; do
  set -- $step
  eidnara $2 $3 2>&1 | plain > $out/$1-$2-$3.txt; echo "exit $?" >> $out/$1-$2-$3.txt
done
rm -rf "$XDG_DATA_HOME"
echo RESTART-DONE $cell
