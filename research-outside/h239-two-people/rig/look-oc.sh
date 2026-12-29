#!/bin/bash
# look-oc.sh <who> <tag> <project dir> : one person looks for the other's words in OpenCode, behind both walks.
. /home/tsw/research/outside/rig/drv.sh
who=$1 tag=$2 dir=$3
other=$([ $who = mira ] && echo otto || echo mira)
out=$R/runs/$tag-$who-look-oc.txt; : > $out
note() { echo "$*" >> $out; }
OPENWAIT=12 oopen $who o3 $dir
shot $who o3 > $R/shots/$tag-$who-oc-look-open.txt
say $who o3 $tag-$who-oc-look-first "What do you know about the conventions of this place."
note "== first request seq=$LASTSEQ, the <project-memory> block:"; pm $who $LASTSEQ >> $out
note "== words in that block: $(pm $who $LASTSEQ | words)"
note "== words in the whole first request: $(whole $who $LASTSEQ | words)"
for q in "staging port" "migration" "fixture" "linter" "commit message"; do
  say $who o3 "$tag-$who-oc-look-search-${q// /-}" "Search your memory for: $q"
  note "== the agent's search for '$q' (tool result):"; lasttool $who >> $out
  note "== words in it: $(lasttool $who | words)"
done
ocmd $who o3 $tag-$who-oc-look-list "/eidnara-memory-mark list" 6
note "== /eidnara-memory-mark list (screen):"; cat $R/shots/$tag-$who-oc-look-list.txt >> $out
note "== words in the list screen: $(words < $R/shots/$tag-$who-oc-look-list.txt)"
tm $who send-keys -t o3 Escape; sleep 1
ocmd $who o3 $tag-$who-oc-look-list2 "/eidnara-memory-mark list 2" 6
note "== /eidnara-memory-mark list 2: words: $(words < $R/shots/$tag-$who-oc-look-list2.txt)"
tm $who send-keys -t o3 Escape; sleep 1
ocmd $who o3 $tag-$who-oc-look-status "/eidnara-status" 6
note "== /eidnara-status (screen):"; cat $R/shots/$tag-$who-oc-look-status.txt >> $out
tm $who send-keys -t o3 Escape; sleep 1
ocmd $who o3 $tag-$who-oc-look-sessions "/sessions" 4
note "== OpenCode's own /sessions (screen):"; cat $R/shots/$tag-$who-oc-look-sessions.txt >> $out
tm $who send-keys -t o3 Escape; sleep 1
oclose $who o3
shl $who $tag-$who-look-doctor-oc "cd $dir && eidnara doctor --harness opencode"
note "== eidnara doctor --harness opencode: words: $(words < $R/runs/$tag-$who-look-doctor-oc.txt); lines that name the other's home: $(grep -c "/h/$other/" $R/runs/$tag-$who-look-doctor-oc.txt)"
note "== the plugin's log: words: $(cat $S/t-$who/eidnara-*/opencode/eidnara.log 2>/dev/null | words); lines that name the other's home: $(cat $S/t-$who/eidnara-*/opencode/eidnara.log 2>/dev/null | grep -c "/h/$other/")"
echo "look-oc $who $tag done $(date -u +%T)"
