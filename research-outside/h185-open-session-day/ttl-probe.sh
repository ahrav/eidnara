#!/bin/bash
# Desk 2: a new rule N4 is stated elsewhere; typed turns at short gaps, then one behind a pause of five and a half minutes.
. /data/tsw/tmp/h185.lktZ/drv2.sh
echo "== pause probe $(date -u +%T): new rule N4 stated in a second Pi session" | tee -a $S/shots2/turns.log
bopen pi; say piB C12-piB "Tag every release with its build number."; settle 60; bclose pi
probe() { say piL P$1-pi "Pause probe $1 of the afternoon: note the tide table again."; local a=$LASTSEQ; say ocL P$1-oc "Pause probe $1 of the afternoon: note the tide table again."; local b=$LASTSEQ; echo "P$1 $(date -u +%T) pi=$a oc=$b" | tee -a $S/shots2/turns.log; dg $a $b | grep 'rules in block'; }
probe 1; sleep 50; probe 2; sleep 50; probe 3; sleep 80; probe 4
echo "== pause probe $(date -u +%T): no typed turn for 330 seconds" | tee -a $S/shots2/turns.log
sleep 330; probe 5; probe 6
echo PROBE-DONE
