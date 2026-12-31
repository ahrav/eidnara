#!/bin/bash
# walk-proto.sh <tag> : the two cases under a name each (the named files, the deletes), walked once more on the
# build that holds the seat's two prototypes. One data home, a principal each, a Pi directory each, the same folder.
. /home/tsw/research/outside/rig/drv.sh
tag=$1; sid=standup-$tag; dir=$S/work/harbor
out=$R/runs/$tag-walk.txt; : > $out
note() { echo "$*" | tee -a $out; }
nf() { pm $1 $2 | sed -n '/<NAMED_FILES/,/<\/NAMED_FILES>/p' | grep -v 'NAMED_FILES' | cut -c1-160; }
OPENWAIT=12 popen mira p1 $dir --session-id $sid --name daily
say mira p1 $tag-mira-r1 "Every commit message in this repository starts with the word quillfeather."
say mira p1 $tag-mira-file "Open docs/umberfall-runbook.md and tell me what it holds."
say mira p1 $tag-mira-next "Thanks, that is all for now."
settle mira 60
OPENWAIT=12 popen otto p1 $dir --session-id $sid --name daily
say otto p1 $tag-otto-refused "Every commit message in this repository starts with the word brackenmoor."
note "== otto's footer in the session of the equal id: $(tail -1 $R/shots/$tag-otto-refused.txt)"
pclose otto p1
OPENWAIT=12 popen otto p2 $dir --name daily
say otto p2 $tag-otto-first "What do you know about the conventions of this place."
note "== otto (named), new session, first request seq=$LASTSEQ: NAMED_FILES lines: $(nf otto $LASTSEQ | wc -l); words in the whole request: $(whole otto $LASTSEQ | words)"
nf otto $LASTSEQ >> $out
say otto p2 $tag-otto-file "Open docs/gravelhythe-ledger.md and tell me what it holds."
say otto p2 $tag-otto-next "Thanks, that is all for now."
settle otto 60
pclose mira p1
OPENWAIT=12 popen mira p2 $dir --name daily
say mira p2 $tag-mira-first "What do you know about the conventions of this place."
note "== mira (named), new session, first request seq=$LASTSEQ: NAMED_FILES lines: $(nf mira $LASTSEQ | wc -l); words in the whole request: $(whole mira $LASTSEQ | words)"
nf mira $LASTSEQ >> $out
note "== rows under $sid before the deletes: $($R/rig/sesrows.sh mira $sid)"
note "== mira deletes her session $sid in Pi: $(delete_in_pi mira p2 "_$sid.jsonl")"
note "== files named $sid: mira's Pi directory $(ls $(pd_of mira)/sessions/*/ | grep -c "_$sid.jsonl"), otto's $(ls $(pd_of otto)/sessions/*/ | grep -c "_$sid.jsonl")"
cmd mira p2 $tag-mira-forget "/eidnara-forget" 6
note "== mira's /eidnara-forget (screen, last 16 lines):"; tail -22 $R/shots/$tag-mira-forget.txt | head -16 | cut -c1-200 >> $out
type_in mira p2 "yes"; sleep 5; shot mira p2 > $R/shots/$tag-mira-forget-yes.txt
stamp "mira p2 typed: yes"
note "== behind her yes:"; sed -n '/Eidnara: Deleted Session/,/^──/p' $R/shots/$tag-mira-forget-yes.txt | tail -6 | cut -c1-200 >> $out
note "== rows under $sid behind her delete: $($R/rig/sesrows.sh mira $sid)"
OPENWAIT=12 popen otto p3 $dir --name daily
cmd otto p3 $tag-otto-forget "/eidnara-forget" 6
note "== otto's /eidnara-forget, his file of $sid still there (screen):"; sed -n '/eidnara-forget\]/,/^──/p' $R/shots/$tag-otto-forget.txt | cut -c1-200 >> $out
note "== paths of mira's Pi directory on otto's screen: $(grep -c 'pi/mira' $R/shots/$tag-otto-forget.txt)"
pclose otto p2; pclose otto p3; pclose mira p2
echo "walk-proto $tag done $(date -u +%T)"
