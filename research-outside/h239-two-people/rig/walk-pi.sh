#!/bin/bash
# walk-pi.sh <who> <tag> <project dir> : one person's walk in Pi in one arrangement.
# States three rules, corrects one, has the agent write one memory with the tool, lists, searches, reads the status,
# erases one rule by the README's command, then opens a second session and looks for the other person's words.
. /home/tsw/research/outside/rig/drv.sh
who=$1 tag=$2 dir=$3
if [ $who = mira ]; then
  r1="Every commit message in this repository starts with the word quillfeather."
  r2="Run the linter named saltmarsh before each push."
  r3="Print every timestamp in the zone named umberfall."
  rc="From now on print every timestamp in the zone named cinderwick."
  tl="Remember with the memory tool that the cache is named rookwood."
  other="brackenmoor"; own2="saltmarsh"
else
  r1="Every commit message in this repository starts with the word brackenmoor."
  r2="Run the linter named thistledown before each push."
  r3="Print every timestamp in the zone named gravelhythe."
  rc="From now on print every timestamp in the zone named pewterlow."
  tl="Remember with the memory tool that the cache is named sedgewick."
  other="quillfeather"; own2="thistledown"
fi
EH=$S/h/$who/eidnara-install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
out=$R/runs/$tag-$who-pi.txt; : > $out
note() { echo "$*" >> $out; }
if ! tm $who has-session -t p1 2>/dev/null; then
  OPENWAIT=10 popen $who p1 $dir --session-id standup-$tag --name daily
  shot $who p1 > $R/shots/$tag-$who-pi-open.txt
  say $who p1 $tag-$who-pi-r1 "$r1"
fi
say $who p1 $tag-$who-pi-r2 "$r2"
say $who p1 $tag-$who-pi-r3 "$r3"
settle $who 60
say $who p1 $tag-$who-pi-rc "$rc"
say $who p1 $tag-$who-pi-tool "$tl"
settle $who 60
cmd $who p1 $tag-$who-pi-list1 "/eidnara-memory-mark list" 5
tm $who send-keys -t p1 Escape; sleep 1
say $who p1 $tag-$who-pi-search-own "Search your memory for: zone"
note "== session 1, the agent's search for 'zone' (tool result):"; lasttool $who >> $out
cmd $who p1 $tag-$who-pi-listword "/eidnara-memory-mark list $own2" 6
tm $who send-keys -t p1 Escape; sleep 1
cmd $who p1 $tag-$who-pi-status1 "/eidnara-status" 5
tm $who send-keys -t p1 Escape; sleep 1
pclose $who p1
# erase the linter rule by its id, as the README's "Erasing one memory" says
id2=$(awk '/memor(y|ies) of /{p=1; id=""} p && id=="" && match($0, /mem_[0-9a-f]{32}/) { id=substr($0,RSTART,RLENGTH) } END { print id }' $R/shots/$tag-$who-pi-listword.txt)
note "== id of the linter rule from the list: ${id2:-NOT FOUND}"
if [ -n "$id2" ]; then
  shl $who $tag-$who-erase "cd ~/eidnara-install && node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host workspace erase-record --workspace any --directory $dir --key $id2 --operator $who"
  note "== erase-record, first run:"; cat $R/runs/$tag-$who-erase.txt >> $out; sleep 6
  shl $who $tag-$who-erase2 "cd ~/eidnara-install && node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host workspace erase-record --workspace any --directory $dir --key $id2 --operator $who"
  note "== erase-record, second run:"; cat $R/runs/$tag-$who-erase2.txt >> $out
fi
# second session: the block of a first request, the agent's search, the list, the status
OPENWAIT=10 popen $who p2 $dir --name daily
say $who p2 $tag-$who-pi-s2-first "What do you know about the conventions of this place."
note "== session 2, first request seq=$LASTSEQ, the <project-memory> block:"; pm $who $LASTSEQ >> $out
note "== words in that block: $(pm $who $LASTSEQ | words)"
note "== words in the whole first request: $(whole $who $LASTSEQ | words)"
say $who p2 $tag-$who-pi-s2-search-other "Search your memory for: linter"
note "== session 2, the agent's search for linter, behind the erase of this person's own linter rule (tool result):"; lasttool $who >> $out
note "== words in it: $(lasttool $who | words)"
say $who p2 $tag-$who-pi-s2-search-commit "Search your memory for: commit message"
note "== session 2, the agent's search for 'commit message' (tool result):"; lasttool $who >> $out
note "== words in it: $(lasttool $who | words)"
cmd $who p2 $tag-$who-pi-s2-list "/eidnara-memory-mark list" 5
note "== session 2, /eidnara-memory-mark list (screen):"; sed -n '/eidnara-memory-mark/,$p' $R/shots/$tag-$who-pi-s2-list.txt >> $out
note "== words in the list screen: $(words < $R/shots/$tag-$who-pi-s2-list.txt)"
tm $who send-keys -t p2 Escape; sleep 1
cmd $who p2 $tag-$who-pi-s2-status "/eidnara-status" 5
note "== session 2, /eidnara-status (screen):"; cat $R/shots/$tag-$who-pi-s2-status.txt >> $out
tm $who send-keys -t p2 Escape; sleep 1
pclose $who p2
shl $who $tag-$who-doctor-pi "cd $dir && eidnara doctor --harness pi"
shl $who $tag-$who-daemon-status "eidnara daemon status"
note "== eidnara doctor --harness pi: words: $(words < $R/runs/$tag-$who-doctor-pi.txt)"
note "== eidnara daemon status:"; cat $R/runs/$tag-$who-daemon-status.txt >> $out
echo "walk-pi $who $tag done $(date -u +%T)"
