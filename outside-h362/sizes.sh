#!/usr/bin/env bash
# The pairs that change a size, for one harness and one build (outside seat h362).
# usage: H362_BIN=<test binary> H362_OUT=<directory> sizes.sh HARNESS
set -euo pipefail
h=$1
run=~/research/outside/h362/run.sh
S=$(cat ~/research/outside/scratch-path.txt); OUT=${H362_OUT:-$S/out}
R1="amber lantern folds seven quiet maps"; R1t="olive lantern folds eight quiet maps"; R1l="amber lantern folds seventy quiet maps"
R2="copper kettle hums beside the north stair"; R3="granite whistle borrows a slow umbrella"
BE="hollow comet paints the winter ladder"
AN="The vault holds nine coins, the ledger agrees."; ANl="The vault holds nine coins, the ledger agrees. So it is done."
RE="I weigh the two counts against each other."
L='["vault"]'
rep() { local line="" i; for i in $(seq 1 $1); do line="$line $R1"; done; echo "${line# }"; }
L98=$(rep 14); L103="$(rep 14) and one more map still"; L105=$(rep 15)
for n in 1 2 3 4 5; do $run $h-A$n $h "$L" "$R1" "$R2" "$R3" "$BE" true "$AN" "$RE"; done
$run $h-Ct   $h "$L" "$R1t" "$R2" "$R3" "$BE" true "$AN" "$RE"
$run $h-Cb   $h "$L" "$R1l" "$R2" "$R3" "$BE" true "$AN" "$RE"
$run $h-Cs   $h "$L" "$R1" "$R2" "$R3" "$BE" false "$AN" "$RE"
$run $h-E2   $h "$L" "$R1" "$R2" "$R3" "$BE" true "$ANl" "$RE"
$run $h-L98  $h "$L" "$L98" "$R2" "$R3" "$BE" true "$AN" "$RE"
$run $h-L103 $h "$L" "$L103" "$R2" "$R3" "$BE" true "$AN" "$RE"
$run $h-L105 $h "$L" "$L105" "$R2" "$R3" "$BE" true "$AN" "$RE"
$run $h-Yes  $h "$L" "$R1" "$R2" "true" "$BE" true "$AN" "$RE"
$run $h-No   $h "$L" "$R1" "$R2" "false" "$BE" true "$AN" "$RE"
$run $h-P1   $h "$L" "$R1" "$R2" "000000" "$BE" true "$AN" "$RE"
$run $h-P3   $h "$L" "$R1" "$R2" "002112" "$BE" true "$AN" "$RE"
cd "$OUT"; export LC_ALL=C
for f in $h-*.tsv; do ~/research/outside/h362/norm.sh "$f" > "${f%.tsv}.set"; done
~/research/outside/h362/mask.sh $h-A[1-5].set > $h-A.mask
short() { cut -f1 "$1" | sed -E 's/\/[0-9]+/\/N/g; s/^.*(store\.db|kernel\.sqlite)://' | sort -u | tr '\n' ' '; }
row() { # base other what
  ~/research/outside/h362/flows.sh $h-$1.set $h-$2.set $h-A.mask > $h-$1-$2.flows || true
  printf '%s\t%s\t%s\t%s\t%s keys\t%s prompt lines\t%s\n' $h $1 $2 "$3" "$(cut -f1 $h-$1-$2.flows | sort -u | wc -l)" \
    "$(diff $h-$1.prompts.txt $h-$2.prompts.txt | grep -c '^[<>]' || true)" "$(short $h-$1-$2.flows)"
}
row A1 A2 "nothing"
row A1 Ct "first result: 7 against 8 tokens at 36 bytes"
row A1 Cb "first result: 36 against 38 bytes at 7 tokens"
row A1 Cs "first result: failed against completed"
row A1 E2 "answer: 46 bytes, 10 tokens against 61 bytes, 15 tokens"
row L98 L103 "first result: 98 against 103 tokens (517 against 540 bytes)"
row L98 L105 "first result: 98 against 105 tokens (517 against 554 bytes)"
row Yes No "third result: true against false (4 against 5 bytes, 1 token each)"
row P1 P3 "third result: 000000 against 002112 (6 bytes each, 1 against 3 tokens)"
