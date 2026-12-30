#!/bin/bash
# replay.sh: the findings of the walk once more, each from its start, on a fresh data root (r5) with a fresh home and
# two fresh checkouts (seat h342). Everything goes to out/replay.log. Run with the stage up and the daemon of r5 started.
S=/data/tsw/tmp/h342.zRFFH2
A=$S/w5/alpha; B=$S/w5/beta
LOG=$S/out/replay.log
export H342_HOME=$S/h-rep
cd $S/rig
note() { printf '\n## %s  [%s]\n' "$*" "$(date -u +%H:%M:%S)" | tee -a $LOG; }
rec() {
  printf '$ %s\n' "$*" | sed "s|$S|\$S|g" | tee -a $LOG
  "$@" 2>&1 | sed "s|$S|\$S|g" | tee -a $LOG
  local rc=${PIPESTATUS[0]}
  printf '(exit %s)\n' "$rc" | tee -a $LOG
}
host() { rec ./host.sh r5 "$@"; }
st() { ./st.sh "$1"; }
say() { printf '> %s types: %s\n' "$1" "$2" | tee -a $LOG; st "{\"op\":\"say\",\"label\":\"$1\",\"text\":\"$2\"}" | jq -r '"  answer: " + (.reply // .error)' | cut -c1-400 | tee -a $LOG; }
open() { st "{\"op\":\"$1\",\"lane\":\"$2\",\"place\":\"$3\",\"label\":\"$4\",\"cell\":\"$4\"}" > /dev/null; echo "opened $4 ($1) in ${3#$S/}" | tee -a $LOG; }
quit() { st "{\"op\":\"quit\",\"label\":\"$1\"}" > /dev/null; }
show() { ./host.sh r5 workspace show --workspace any --directory "$1" 2>/dev/null | tee -a $LOG; }
snap() { /usr/bin/bun dump.ts $S/d/r5 $S/out/dumps/$1.jsonl > /dev/null; }
ids() {
  AID=$(jq -r 'select(.t=="store.memory_capture_jobs") | .r | select(.session_id=="'"$1"'") | .project' $S/out/dumps/$3.jsonl | head -1)
  BID=$(jq -r 'select(.t=="store.memory_capture_jobs") | .r | select(.session_id=="'"$2"'") | .project' $S/out/dumps/$3.jsonl | head -1)
}
cmpd() { H342_A_ID=$AID H342_A_PATH=$A H342_B_ID=$BID H342_B_PATH=$B /usr/bin/bun cmp.ts $S/out/dumps/$1.jsonl $S/out/dumps/$2.jsonl $S/out/dumps/$1--$2.diff | jq -c '{B_rows, B_equal, gone, came}' | tee -a $LOG; }
probe() {
  local ws=$1 tag=$2 kind=${3:-pi} place=${4:-$S/w5/$1} lane=rpra; [ "$ws" = beta ] && lane=rprb
  local label=rp-$ws-$kind-$tag
  st "{\"op\":\"$kind\",\"lane\":\"$lane\",\"place\":\"$place\",\"label\":\"$label\",\"cell\":\"$label\"}" > /dev/null
  st "{\"op\":\"say\",\"label\":\"$label\",\"text\":\"hello probe\"}" > /dev/null
  st "{\"op\":\"block\",\"lane\":\"$lane\",\"cell\":\"$label\",\"i\":0,\"save\":\"$S/out/blocks/$label.block.txt\"}" > /dev/null
  st "{\"op\":\"quit\",\"label\":\"$label\"}" > /dev/null
  printf 'next %s session of %s (%s): %s bytes, sha256 %s, marks %s\n' "$kind" "$ws" "$tag" "$(wc -c < $S/out/blocks/$label.block.txt)" "$(sha256sum < $S/out/blocks/$label.block.txt | cut -c1-16)" "$(grep -o 'zq[0-9][a-z][0-9]*' $S/out/blocks/$label.block.txt | sort -u | tr '\n' ' ')" | tee -a $LOG
}
delete_until_done() {
  local n=0
  while :; do
    n=$((n + 1))
    ./host.sh r5 workspace delete-memory --workspace any --directory "$1" --operator ops-h342 > $S/t/del.out 2> /dev/null; rc=$?
    printf 'delete run %s: %s (exit %s)\n' "$n" "$(head -1 $S/t/del.out)" "$rc" | tee -a $LOG
    [ $rc -eq 0 ] && break; [ $n -ge 12 ] && break; sleep 3
  done
}

: > $LOG
note "R1 created by first use (build f5f554ed3, fresh root r5)"
open pi rapi $A ra-pi; open oc raoc $A ra-oc; open pi rbpi $B rb-pi; open oc rboc $B rb-oc
say ra-pi "We always run the alpha linter before a commit zq1a1."
say ra-oc "We always tag alpha releases on Friday zq1a2."
say rb-pi "We always squash beta commits before merging zq2b1."
say rb-oc "We always write beta changelogs by hand zq2b2."
sleep 8; show $A; show $B
snap r-0
APS=$(jq -r 'select(.opened) | .state.data.sessionId // empty' $S/rec/ra-pi.jsonl | head -1); BPS=$(jq -r 'select(.opened) | .state.data.sessionId // empty' $S/rec/rb-pi.jsonl | head -1)
ids "$APS" "$BPS" r-0; echo "alpha $AID beta $BID" | tee -a $LOG

note "R2 the README's first form: archive by the name, no --directory"
host workspace archive --workspace alpha --operator ops-h342
show $A
host workspace restore --workspace alpha --operator ops-h342

note "R3 archive by the directory, sentences typed in the open sessions, the drop, the restore"
probe beta r3-before
snap r3-a; host workspace archive --workspace any --directory $A --operator ops-h342; snap r3-b; cmpd r3-a r3-b
probe beta r3-after
say ra-pi "We always pin alpha dependencies zq1a3."
say ra-oc "We always review alpha migrations twice zq1a4."
printf 'Pi /eidnara-status: ' | tee -a $LOG; st '{"op":"cmd","label":"ra-pi","text":"/eidnara-status"}' | grep -o 'Memory Project.*' | cut -c1-260 | tee -a $LOG
printf 'Pi drop-waiting: ' | tee -a $LOG; st '{"op":"cmd","label":"ra-pi","text":"/eidnara-memory-mark drop-waiting"}' | jq -r '.answer | join(" ")' | cut -c1-260 | tee -a $LOG
printf 'OpenCode drop-waiting: ' | tee -a $LOG; st '{"op":"cmd","label":"ra-oc","name":"eidnara-memory-mark","args":"drop-waiting"}' | jq -r .answer | cut -c1-260 | tee -a $LOG
echo "what the open Pi session was told so far (its asked answers among it):" | tee -a $LOG; st '{"op":"told","label":"ra-pi"}' | jq -r '.told[] | "  " + .[0:100]' | tee -a $LOG
show $A
host workspace restore --workspace any --directory $A --operator ops-h342
say ra-pi "what do we do before a commit?"
say ra-oc "what do we do on Friday?"
sleep 10; show $A; probe alpha r3-restored

note "R4 an OpenCode session started below the root, against an archive of the root"
open oc raoc $A/sub rs-oc
say rs-oc "We always vendor alpha sub modules zq1a50."
sleep 6
host workspace archive --workspace any --directory $A --operator ops-h342
say rs-oc "We always fuzz alpha sub parsers zq1a52."
sleep 6
probe alpha r4-sub oc $A/sub
show $A/sub
host workspace archive --workspace any --directory $A/sub --operator ops-h342
quit rs-oc

note "R5 still archived: a sentence typed in each open session, then the delete, then the restore"
say ra-pi "We always keep alpha secrets out of logs zq1e1."
say ra-oc "We always expire alpha tokens daily zq1e2."
probe beta r5-before
snap r5-a; delete_until_done $A; snap r5-b; cmpd r5-a r5-b
probe beta r5-after
show $A
host workspace restore --workspace any --directory $A --operator ops-h342
say ra-pi "We always start alpha anew zq1e3."
say ra-oc "We always start alpha afresh zq1e4."
sleep 10; show $A; probe alpha r5-recreated

note "R6 the put-back: the block's lines as the operator's records, delete, a seeding put each, show, the next block"
grep -E '^mem_' $S/out/blocks/rp-alpha-pi-r5-recreated.block.txt | sed 's/^mem_[0-9a-f]*: //' > $S/t/records.txt; wc -l < $S/t/records.txt | tee -a $LOG
delete_until_done $A; show $A
rec touch $S/d/r5/eidnara/portable-seeding.marker
n=0; while IFS= read -r line; do n=$((n + 1)); ./host.sh r5 gateway --seed "{\"workspace\":\"any\",\"directory\":\"$A\",\"existing_project\":true,\"write\":{\"put\":{\"name\":\"back-$n\",\"memory\":{\"category\":\"PROJECT_RULES\",\"summary\":\"$line\",\"rationale\":\"\",\"source_kind\":\"user\",\"lineage\":\"eidnara_memory\"}}}}" 2>&1 | tee -a $LOG; done < $S/t/records.txt
show $A; probe alpha r6-put-back

note "R7 step 2 and 3 of the move with the sessions open"
st '{"op":"sh","lane":"rop","argv":["eidnara","daemon","stop"]}' | jq -r .out | head -1 | tee -a $LOG
date -u +%H:%M:%S.%N | cut -c1-12 | tee -a $LOG; st '{"op":"sh","lane":"rop","argv":["eidnara","daemon","status"]}' | jq -r .out | head -1 | tee -a $LOG
say rb-pi "We always sign beta tags zq2b3."
date -u +%H:%M:%S.%N | cut -c1-12 | tee -a $LOG; st '{"op":"sh","lane":"rop","argv":["eidnara","daemon","status"]}' | jq -r .out | head -1 | tee -a $LOG
for s in ra-pi ra-oc rb-pi rb-oc; do quit $s; done
st '{"op":"sh","lane":"rop","argv":["eidnara","daemon","stop"]}' | jq -r .out | head -1 | tee -a $LOG
st '{"op":"sh","lane":"rop","argv":["eidnara","daemon","status"]}' | jq -r .out | head -1 | tee -a $LOG
echo "REPLAY-DONE $(date -u +%H:%M:%S)" | tee -a $LOG
