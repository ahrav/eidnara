#!/bin/bash
# named.sh <who> <tag> <project dir> : behind "principal": "<who>" in the person's user file, the person states two
# new rules in a new Pi session, has the agent write one memory with the tool, and lists.
. /home/tsw/research/outside/rig/drv.sh
who=$1 tag=$2 dir=$3
if [ $who = mira ]; then
  r1="Tag every release with the word yarrowgate."; r2="Wrap every network call in the helper named zephyrmoor."
else
  r1="Tag every release with the word alderwick."; r2="Wrap every network call in the helper named birchholt."
fi
out=$R/runs/$tag-$who-named.txt; : > $out
note() { echo "$*" >> $out; }
OPENWAIT=10 popen $who p6 $dir --name daily
shot $who p6 > $R/shots/$tag-$who-named-open.txt
say $who p6 $tag-$who-named-r1 "$r1"
note "== first request of the named session seq=$LASTSEQ: block words: $(pm $who $LASTSEQ | words); statements in the block: $(pm $who $LASTSEQ | grep -c '^mem_')"
say $who p6 $tag-$who-named-r2 "$r2"
settle $who 60
cmd $who p6 $tag-$who-named-list "/eidnara-memory-mark list" 5
note "== /eidnara-memory-mark list (screen):"; sed -n '/\[\/eidnara-memory-mark\]/,$p' $R/shots/$tag-$who-named-list.txt >> $out
tm $who send-keys -t p6 Escape; sleep 1
pclose $who p6
echo "named $who $tag done $(date -u +%T)"
