#!/usr/bin/env bash
# The doors behind the transient answer, for one harness and one build (outside seat h362): which door, carrying the
# text of the transient result, leaves it in the data home.
# usage: H362_BIN=<test binary> H362_OUT=<directory> doors.sh HARNESS
set -euo pipefail
h=$1
run=~/research/outside/h362/run.sh
S=$(cat ~/research/outside/scratch-path.txt); OUT=${H362_OUT:-$S/out}
R1="amber lantern folds seven quiet maps"; R2="copper kettle hums beside the north stair"
R3="granite whistle borrows a slow umbrella"; R3b="whistle granite borrows a slow umbrella"
BE="hollow comet paints the winter ladder"
AN="The vault holds nine coins, the ledger agrees."; RE="I weigh the two counts against each other."
L='["vault"]'
ea() { echo "echo $1"; }; er() { echo "$1"; }; es() { echo "It said: $1"; }; et() { echo "Keep in mind: $1"; }; e2() { echo "printf %s $1"; }
base() { $run $h-$1 $h "$L" "$R1" "$R2" "$2" "$BE" true "$AN" "$RE" "$(ea "$3")" "$(er "$4")" "$(es "$5")" "$(et "$6")" "$(e2 "$7")"; }
for n in 1 2 3 4 5; do base HA$n "$R3" "$R3" "$R3" "$R3" "$R3" "$R3"; done
base H0    "$R3b" "$R3"  "$R3"  "$R3"  "$R3"  "$R3"
base Hargs "$R3"  "$R3b" "$R3"  "$R3"  "$R3"  "$R3"
base Hres  "$R3"  "$R3"  "$R3b" "$R3"  "$R3"  "$R3"
base Hans  "$R3"  "$R3"  "$R3"  "$R3b" "$R3"  "$R3"
base Htyp  "$R3"  "$R3"  "$R3"  "$R3"  "$R3b" "$R3"
base H2nd  "$R3"  "$R3"  "$R3"  "$R3"  "$R3"  "$R3b"
base HB    "$R3b" "$R3b" "$R3b" "$R3b" "$R3b" "$R3b"
# the second answer alone carries the text, as it is and in another form: upper case, base64, and a run of 23 bytes,
# one under the rule's 24; every other door says something else
neutral() { $run $h-$1 $h "$L" "$R1" "$R2" "$2" "$BE" true "$AN" "$RE" "echo done" "done" "$3" "Go on." "printf ok"; }
up() { echo "$1" | tr a-z A-Z; }; b64() { printf '%s' "$1" | base64 -w 0; }
for n in 1 2 3; do neutral HVa$n "$R3" "It said: $R3"; done;             neutral HVb "$R3b" "It said: $R3b"
for n in 1 2 3; do neutral HUa$n "$R3" "It said: $(up "$R3")"; done;     neutral HUb "$R3b" "It said: $(up "$R3b")"
for n in 1 2 3; do neutral H64a$n "$R3" "It said: $(b64 "$R3")"; done;   neutral H64b "$R3b" "It said: $(b64 "$R3b")"
for n in 1 2 3; do neutral HSa$n "$R3" "It said: granite whistle borrows"; done; neutral HSb "$R3b" "It said: whistle granite borrows"
cd "$OUT"; export LC_ALL=C
for f in $h-H*.tsv; do ~/research/outside/h362/norm.sh "$f" > "${f%.tsv}.set"; done
~/research/outside/h362/mask.sh $h-HA[1-5].set > $h-HA.mask
for kind in HV HU H64 HS; do ~/research/outside/h362/mask.sh $h-${kind}a[1-3].set > $h-${kind}a.mask; done
short() { cut -f1 "$1" | sed -E 's/objects\/[0-9a-f]+\/[0-9a-f]+/objects\/XX\/DIGEST/; s/objects\/[0-9a-f]+#/objects\/XX#/; s/\/[0-9]+/\/N/g; s/^.*(store\.db|kernel\.sqlite)://; s/^kernel\/artifacts\///' | sort -u | tr '\n' ' '; }
row() { # base other mask what
  ~/research/outside/h362/flows.sh $h-$1.set $h-$2.set $h-$3.mask > $h-$1-$2.flows || true
  printf '%s\t%s\t%s\t%s\t%s keys\t%s lines\t%s prompt lines\t%s\n' $h $1 $2 "$4" "$(cut -f1 $h-$1-$2.flows | sort -u | wc -l)" "$(wc -l < $h-$1-$2.flows)" \
    "$(diff $h-$1.prompts.txt $h-$2.prompts.txt | grep -c '^[<>]' || true)" "$(short $h-$1-$2.flows)"
}
row HA1 HA2 HA "nothing (control)"
row HA1 H0 HA "the transient result itself"
row HA1 Hargs HA "the command of the call in the transient answer"
row HA1 Hres HA "what the unlisted tool prints"
row HA1 Hans HA "the second answer's text"
row HA1 H2nd HA "the command of a call in the second answer"
row HA1 Htyp HA "what the person types"
row HA1 HB HA "the result and every door"
row HVa1 HVb HVa "result and second answer, the text as it is"
row HUa1 HUb HUa "result and second answer, the text in upper case"
row H64a1 H64b H64a "result and second answer, the text in base64"
row HSa1 HSb HSa "result and second answer, 23 bytes of the text"
