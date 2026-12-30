#!/usr/bin/env bash
# The pairs behind the last pass (outside seat h362): the status, a to-do list that holds the result's text, a
# wrapup, a flush, and a second daemon over the same root with one more pass.
# usage: H362_BIN=<test binary> H362_OUT=<directory> after.sh HARNESS
set -euo pipefail
h=$1
run=~/research/outside/h362/run.sh
S=$(cat ~/research/outside/scratch-path.txt); OUT=${H362_OUT:-$S/out}
R1="amber lantern folds seven quiet maps";      R1b="quiet lantern folds seven amber maps"
R2="copper kettle hums beside the north stair"; R2b="copper kettle hums beside the south stair"
R3="granite whistle borrows a slow umbrella";   R3b="whistle granite borrows a slow umbrella"
BE="hollow comet paints the winter ladder";     BEb="hollow comet paints the summer ladder"
AN="The vault holds nine coins, the ledger agrees."; ANb="The vault holds five coins, the ledger agrees."
RE="I weigh the two counts against each other.";     REb="I weigh the six counts against each other."
calls() { jq -c -n --arg text "$1" '[
  {method: "session.status", session_id: "ses", looks: true},
  {method: "todo_state.set", session_id: "ses", owner_message_id: "c3",
   state_json: ([{id: "1", content: $text, status: "pending", priority: "high"}] | tojson)},
  {method: "session.wrapup", session_id: "ses"},
  {method: "session.flush", session_id: "ses"},
  {method: "session.status", session_id: "ses"}]'; }
one() { # label tools r1 r2 r3 beside answer reasoning todo
  H362_CALLS=$(calls "$9") H362_RESTART=true $run $h-$1 $h "$2" "$3" "$4" "$5" "$6" true "$7" "$8"; }
L='["vault"]'; U='[]'
for n in 1 2 3 4 5; do one QA$n "$L" "$R1" "$R2" "$R3" "$BE" "$AN" "$RE" "$R3"; done
one QB  "$L" "$R1b" "$R2b" "$R3b" "$BEb" "$ANb" "$REb" "$R3b"
one QT  "$L" "$R1" "$R2" "$R3" "$BE" "$AN" "$RE" "$R3b"
for n in 1 2 3; do one QUA$n "$U" "$R1" "$R2" "$R3" "$BE" "$AN" "$RE" "$R3"; done
one QUB "$U" "$R1b" "$R2b" "$R3b" "$BEb" "$ANb" "$REb" "$R3b"
one QUT "$U" "$R1" "$R2" "$R3" "$BE" "$AN" "$RE" "$R3b"
cd "$OUT"; export LC_ALL=C
for f in $h-Q*.tsv; do ~/research/outside/h362/norm.sh "$f" > "${f%.tsv}.set"; done
~/research/outside/h362/mask.sh $h-QA[1-5].set > $h-QA.mask
~/research/outside/h362/mask.sh $h-QUA[1-3].set > $h-QUA.mask
short() { cut -f1 "$1" | sed -E 's/objects\/[0-9a-f]+\/[0-9a-f]+/objects\/XX\/DIGEST/; s/objects\/[0-9a-f]+#/objects\/XX#/; s/\/[0-9]+/\/N/g; s/^.*(store\.db|kernel\.sqlite)://; s/^kernel\/artifacts\///' | sort -u | tr '\n' ' '; }
row() { # base other mask what
  ~/research/outside/h362/flows.sh $h-$1.set $h-$2.set $h-$3.mask > $h-$1-$2.flows || true
  local n d=0 l
  n=$(grep -c '"action"' $h-$1.served.jsonl)
  for l in $(seq 1 $(wc -l < $h-$1.served.jsonl)); do
    [ $l -ge $((n-2)) ] || continue
    cmp -s <(sed -n "${l}p" $h-$1.served.jsonl) <(sed -n "${l}p" $h-$2.served.jsonl) || d=$((d+1))
  done
  printf '%s\t%s\t%s\t%s\t%s keys\t%s lines\t%s prompt lines\t%s answers behind the fold differ\t%s\n' $h $1 $2 "$4" "$(cut -f1 $h-$1-$2.flows | sort -u | wc -l)" "$(wc -l < $h-$1-$2.flows)" \
    "$(diff $h-$1.prompts.txt $h-$2.prompts.txt | grep -c '^[<>]' || true)" "$d" "$(short $h-$1-$2.flows)"
}
row QA1 QA2 QA "nothing (control)"
row QA1 QB QA "every transient place and the to-do list, listed"
row QA1 QT QA "the to-do list alone, listed"
row QUA1 QUB QUA "every place and the to-do list, unlisted"
row QUA1 QUT QUA "the to-do list alone, unlisted"
