#!/bin/bash
# walk-oc.sh <who> <tag> <project dir> : one person's walk in OpenCode in one arrangement.
# States three rules, corrects one, lists, searches, reads the status, erases one rule by the README's command.
. /home/tsw/research/outside/rig/drv.sh
who=$1 tag=$2 dir=$3
if [ $who = mira ]; then
  r1="Name every migration file with the prefix dovetail."
  r2="Keep the staging port under the name heronsgate."
  r3="Store every fixture under the folder named larkspur."
  rc="From now on store every fixture under the folder named mistlethrush."
  own2="heronsgate"
else
  r1="Name every migration file with the prefix foxglove."
  r2="Keep the staging port under the name ironbarrow."
  r3="Store every fixture under the folder named nettlecombe."
  rc="From now on store every fixture under the folder named oxlip."
  own2="ironbarrow"
fi
out=$R/runs/$tag-$who-oc.txt; : > $out
note() { echo "$*" >> $out; }
OPENWAIT=12 oopen $who o1 $dir
shot $who o1 > $R/shots/$tag-$who-oc-open.txt
say $who o1 $tag-$who-oc-r1 "$r1"
say $who o1 $tag-$who-oc-r2 "$r2"
say $who o1 $tag-$who-oc-r3 "$r3"
settle $who 60
say $who o1 $tag-$who-oc-rc "$rc"
settle $who 60
ocmd $who o1 $tag-$who-oc-list1 "/eidnara-memory-mark list" 6
note "== /eidnara-memory-mark list (screen):"; cat $R/shots/$tag-$who-oc-list1.txt >> $out
tm $who send-keys -t o1 Escape; sleep 1
say $who o1 $tag-$who-oc-search-own "Search your memory for: fixture"
note "== the agent's search for 'fixture' (tool result):"; lasttool $who >> $out
ocmd $who o1 $tag-$who-oc-listword "/eidnara-memory-mark list $own2" 6
tm $who send-keys -t o1 Escape; sleep 1
ocmd $who o1 $tag-$who-oc-status1 "/eidnara-status" 6
note "== /eidnara-status (screen):"; cat $R/shots/$tag-$who-oc-status1.txt >> $out
tm $who send-keys -t o1 Escape; sleep 1
oclose $who o1
id2=$(awk '/memor(y|ies) of /{p=1; id=""} p && id=="" && match($0, /mem_[0-9a-f]{32}/) { id=substr($0,RSTART,RLENGTH) } END { print id }' $R/shots/$tag-$who-oc-listword.txt)
note "== id of the staging-port rule from the list: ${id2:-NOT FOUND}"
if [ -n "$id2" ]; then
  shl $who $tag-$who-oc-erase "cd ~/eidnara-install && node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host workspace erase-record --workspace any --directory $dir --key $id2 --operator $who"
  note "== erase-record, first run:"; cat $R/runs/$tag-$who-oc-erase.txt >> $out; sleep 6
  shl $who $tag-$who-oc-erase2 "cd ~/eidnara-install && node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host workspace erase-record --workspace any --directory $dir --key $id2 --operator $who"
  note "== erase-record, second run:"; cat $R/runs/$tag-$who-oc-erase2.txt >> $out
fi
echo "walk-oc $who $tag done $(date -u +%T)"
