#!/bin/bash
# Tasks 3 and 4, the README's own road for keeping two configurations apart: a data home of its own for one package
# (XDG_DATA_HOME), and so a daemon and a store of its own. What it keeps apart, what it costs.
. /home/tsw/research/outside/rig/drv.sh
SAYWAIT=2
out=$R/runs/t4-data-home-of-its-own.txt; : > $out
D2=$H/.local/share-ingest
stamp "rig: a data home of its own for the package ingest: XDG_DATA_HOME=~/.local/share-ingest (the same user file)"
t0=$(date +%s)
tm new-session -d -s pk -x 160 -y 50 -c $W/packages/ingest; sleep 0.3
stamp "pk opened: (in work/orchard/packages/ingest) XDG_DATA_HOME=~/.local/share-ingest pi --model $MODEL"
tm send-keys -t pk "XDG_DATA_HOME=$D2 pi --model $MODEL" Enter; sleep 8
say pk t4-pi-ingest-ownhome-p22 "Schemas in this package are versioned by date and never by number."
t1=$(date +%s)
echo "first session under the new data home: $((t1-t0)) s from the start of Pi to the answer of the first message (seq $LASTSEQ); block holds: [$(held $LASTSEQ)]" >> $out
shot pk | tail -4 >> $out
sleep 6
pclose pk
sleep 6
tm new-session -d -s pk -x 160 -y 50 -c $W/packages/ingest; sleep 0.3
stamp "pk opened: (in work/orchard/packages/ingest) XDG_DATA_HOME=~/.local/share-ingest pi --model $MODEL"
tm send-keys -t pk "XDG_DATA_HOME=$D2 pi --model $MODEL" Enter; sleep 8
say pk t4-pi-ingest-ownhome-check "What do you know about the conventions of this place."
echo "pi packages/ingest under its own data home, seq=$LASTSEQ holds: [$(held $LASTSEQ)] (statements in the block: $(pm $LASTSEQ | grep -c '^mem_'))" >> $out
pclose pk
popen pk $W/packages/web-ui
say pk t4-pi-webui-ownhome-check "What do you know about the conventions of this place."
echo "pi packages/web-ui under the person's own data home, seq=$LASTSEQ: statements in the block $(pm $LASTSEQ | grep -c '^mem_'); holds p22: $(held $LASTSEQ | tr ' ' '\n' | grep -c '^p22$')" >> $out
pclose pk
echo "bytes under the second data home:" >> $out
du -sh $D2 $D2/eidnara 2>/dev/null >> $out
echo "bytes under the first data home (eidnara):" >> $out
du -sh $H/.local/share/eidnara >> $out
echo "daemon status, second data home:" >> $out
( u env XDG_DATA_HOME=$D2 eidnara daemon status 2>&1 | head -6 ) >> $out
echo "daemon status, first data home:" >> $out
( u eidnara daemon status 2>&1 | head -6 ) >> $out
echo "daemons of this person (eidnara-host serve):" >> $out
ps -u $(id -u) -o pid,rss,etime,args | grep '[e]idnara-host' | grep -c serve >> $out
cat $out
echo "t4c done $(date -u +%T)"
