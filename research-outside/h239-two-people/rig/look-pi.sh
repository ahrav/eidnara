#!/bin/bash
# look-pi.sh <who> <tag> <project dir> [pi args...] : one person looks for the other's words in Pi, behind both walks:
# the block of a first request, the agent's search (generic words that both people's rules hold), the list, the
# status, the doctor, the daemon's status, the workspace commands' answers, the daemon's log and the plugin's log.
. /home/tsw/research/outside/rig/drv.sh
who=$1 tag=$2 dir=$3; shift 3
out=$R/runs/$tag-$who-look-pi.txt; : > $out
note() { echo "$*" >> $out; }
OPENWAIT=10 popen $who p3 $dir "$@"
shot $who p3 > $R/shots/$tag-$who-pi-look-open.txt
note "== what the screen said at the open (last lines above the editor):"; grep -v '^$' $R/shots/$tag-$who-pi-look-open.txt | tail -n 12 >> $out
say $who p3 $tag-$who-pi-look-first "What do you know about the conventions of this place."
note "== first request seq=$LASTSEQ, the <project-memory> block:"; pm $who $LASTSEQ >> $out
note "== words in that block: $(pm $who $LASTSEQ | words)"
note "== words in the whole first request: $(whole $who $LASTSEQ | words)"
IFS="|" read -r -a QLIST <<< "${QS:-linter|commit message|zone|cache}"
for q in "${QLIST[@]}"; do
  say $who p3 "$tag-$who-pi-look-search-${q// /-}" "Search your memory for: $q"
  note "== the agent's search for '$q' (tool result):"; lasttool $who >> $out
  note "== words in it: $(lasttool $who | words)"
done
cmd $who p3 $tag-$who-pi-look-list "/eidnara-memory-mark list" 5
note "== /eidnara-memory-mark list (screen):"; sed -n '/\[\/eidnara-memory-mark\]/,$p' $R/shots/$tag-$who-pi-look-list.txt | tail -n +1 >> $out
note "== words in the list screen: $(sed -n '/\[\/eidnara-memory-mark\]/,$p' $R/shots/$tag-$who-pi-look-list.txt | words)"
tm $who send-keys -t p3 Escape; sleep 1
cmd $who p3 $tag-$who-pi-look-list2 "/eidnara-memory-mark list 2" 5
note "== /eidnara-memory-mark list 2 (screen): words: $(sed -n '/\[\/eidnara-memory-mark\]/,$p' $R/shots/$tag-$who-pi-look-list2.txt | tail -n 30 | words)"
tm $who send-keys -t p3 Escape; sleep 1
cmd $who p3 $tag-$who-pi-look-status "/eidnara-status" 5
note "== /eidnara-status (the dialog's lines):"; grep -o '│.*│' $R/shots/$tag-$who-pi-look-status.txt | sed 's/^.*│ \(.*\) │$/\1/' >> $out
tm $who send-keys -t p3 Escape; sleep 1
pclose $who p3
shl $who $tag-$who-look-doctor-pi "cd $dir && eidnara doctor --harness pi"
note "== eidnara doctor --harness pi: words: $(words < $R/runs/$tag-$who-look-doctor-pi.txt); lines that name a path of the other's home: $(grep -c "/h/$([ $who = mira ] && echo otto || echo mira)/" $R/runs/$tag-$who-look-doctor-pi.txt)"
shl $who $tag-$who-look-daemon-status "eidnara daemon status"
note "== eidnara daemon status (capture lines):"; grep -i 'capture' $R/runs/$tag-$who-look-daemon-status.txt >> $out
note "== the daemon's log: words: $(dlog $who | words); lines: $(dlog $who | wc -l); lines that name the other's home: $(dlog $who | grep -c "/h/$([ $who = mira ] && echo otto || echo mira)/")"
note "== the plugin's log ($S/t-$who/eidnara-1001/pi/eidnara.log): words: $(cat $S/t-$who/eidnara-*/pi/eidnara.log 2>/dev/null | words); lines that name the other's home: $(cat $S/t-$who/eidnara-*/pi/eidnara.log 2>/dev/null | grep -c "/h/$([ $who = mira ] && echo otto || echo mira)/")"
echo "look-pi $who $tag done $(date -u +%T)"
