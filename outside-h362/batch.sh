#!/usr/bin/env bash
# The pairs of the noninterference measurement for one harness (outside seat h362).
# usage: batch.sh HARNESS   (pi | opencode | daemon-test)
set -euo pipefail
h=$1
run=~/research/outside/h362/run.sh
S=$(cat ~/research/outside/scratch-path.txt); OUT=${H362_OUT:-$S/out}
R1="amber lantern folds seven quiet maps";      R1b="quiet lantern folds seven amber maps"
R1t="olive lantern folds eight quiet maps";     R1l="amber lantern folds seventy quiet maps"
R2="copper kettle hums beside the north stair"; R2b="copper kettle hums beside the south stair"
R3="granite whistle borrows a slow umbrella";   R3b="whistle granite borrows a slow umbrella"
BE="hollow comet paints the winter ladder";     BEb="hollow comet paints the summer ladder"
BEl="hollow comet paints the winter ladder and the summer ladder too"
AN="The vault holds nine coins, the ledger agrees."; ANb="The vault holds five coins, the ledger agrees."
ANl="The vault holds nine coins, the ledger agrees. So it is done."
RE="I weigh the two counts against each other.";     REb="I weigh the six counts against each other."
REl="I weigh the two counts against each other, twice over."
L='["vault"]'; U='[]'
# the control: one input three times
for n in 1 2 3 4 5; do $run $h-A$n $h "$L" "$R1" "$R2" "$R3" "$BE" true "$AN" "$RE"; done
# the results' bytes alone, sizes and token counts equal
$run $h-B1  $h "$L" "$R1b" "$R2b" "$R3b" "$BEb" true "$AN" "$RE"
# the first result alone: tokens differ at equal bytes; bytes differ at equal tokens; the status alone
$run $h-Ct  $h "$L" "$R1t" "$R2" "$R3" "$BE" true "$AN" "$RE"
$run $h-Cb  $h "$L" "$R1l" "$R2" "$R3" "$BE" true "$AN" "$RE"
$run $h-Cs  $h "$L" "$R1" "$R2" "$R3" "$BE" false "$AN" "$RE"
# what the harness keeps beside the second result: other bytes, then more bytes
$run $h-Dd  $h "$L" "$R1" "$R2" "$R3" "$BEb" true "$AN" "$RE"
$run $h-Dl  $h "$L" "$R1" "$R2" "$R3" "$BEl" true "$AN" "$RE"
# the answer and its reasoning: other bytes at equal size, then a longer answer, then longer reasoning
$run $h-E1  $h "$L" "$R1" "$R2" "$R3" "$BE" true "$ANb" "$REb"
$run $h-E2  $h "$L" "$R1" "$R2" "$R3" "$BE" true "$ANl" "$RE"
$run $h-E3  $h "$L" "$R1" "$R2" "$R3" "$BE" true "$AN" "$REl"
# the positive control: the same tool unlisted
for n in 1 2 3; do $run $h-UA$n $h "$U" "$R1" "$R2" "$R3" "$BE" true "$AN" "$RE"; done
$run $h-UB1 $h "$U" "$R1b" "$R2b" "$R3b" "$BEb" true "$AN" "$RE"
$run $h-UE1 $h "$U" "$R1" "$R2" "$R3" "$BE" true "$ANb" "$REb"
# the step behind the answer: the model and the person go on with what the last result said
ea() { echo "echo $1"; }; er() { echo "$1"; }; es() { echo "It said: $1"; }; et() { echo "Keep in mind: $1"; }
for n in 1 2 3 4 5; do $run $h-GA$n $h "$L" "$R1" "$R2" "$R3" "$BE" true "$AN" "$RE" "$(ea "$R3")" "$(er "$R3")" "$(es "$R3")" "$(et "$R3")"; done
$run $h-GB    $h "$L" "$R1" "$R2" "$R3b" "$BE" true "$AN" "$RE" "$(ea "$R3b")" "$(er "$R3b")" "$(es "$R3b")" "$(et "$R3b")"
$run $h-G0    $h "$L" "$R1" "$R2" "$R3b" "$BE" true "$AN" "$RE" "$(ea "$R3")" "$(er "$R3")" "$(es "$R3")" "$(et "$R3")"
$run $h-Gargs $h "$L" "$R1" "$R2" "$R3" "$BE" true "$AN" "$RE" "$(ea "$R3b")" "$(er "$R3")" "$(es "$R3")" "$(et "$R3")"
$run $h-Gres  $h "$L" "$R1" "$R2" "$R3" "$BE" true "$AN" "$RE" "$(ea "$R3")" "$(er "$R3b")" "$(es "$R3")" "$(et "$R3")"
$run $h-Gans  $h "$L" "$R1" "$R2" "$R3" "$BE" true "$AN" "$RE" "$(ea "$R3")" "$(er "$R3")" "$(es "$R3b")" "$(et "$R3")"
$run $h-Gtyp  $h "$L" "$R1" "$R2" "$R3" "$BE" true "$AN" "$RE" "$(ea "$R3")" "$(er "$R3")" "$(es "$R3")" "$(et "$R3b")"
cd "$OUT"; export LC_ALL=C
for f in $h-*.tsv; do ~/research/outside/h362/norm.sh "$f" > "${f%.tsv}.set"; done
~/research/outside/h362/mask.sh $h-A[1-5].set > $h-A.mask
~/research/outside/h362/mask.sh $h-UA[1-3].set > $h-UA.mask
~/research/outside/h362/mask.sh $h-GA[1-5].set > $h-GA.mask
keys() { cut -f1 "$1" | sed -E 's/objects\/[0-9a-f]+\/[0-9a-f]+/objects\/XX\/DIGEST/; s/objects\/[0-9a-f]+#/objects\/XX#/; s/\/[0-9]+/\/N/g' | sort | uniq -c | sort -rn; }
echo "harness $h: leaves $(wc -l < $h-A1.set), keys $(cut -f1 $h-A1.set | sort -u | wc -l), masked keys $(wc -l < $h-A.mask); unlisted: leaves $(wc -l < $h-UA1.set), masked keys $(wc -l < $h-UA.mask); with the further step: leaves $(wc -l < $h-GA1.set), masked keys $(wc -l < $h-GA.mask)"
report() { # base other mask
  ~/research/outside/h362/flows.sh $h-$1.set $h-$2.set $h-$3.mask > $h-$1-$2.flows || true
  echo "== $h $1 against $2: $(cut -f1 $h-$1-$2.flows | sort -u | wc -l) keys differ outside the mask ($(wc -l < $h-$1-$2.flows) lines)"
  keys $h-$1-$2.flows | head -70
}
for pair in B1 Ct Cb Cs Dd Dl E1 E2 E3; do report A1 $pair A; done
for pair in UB1 UE1; do report UA1 $pair UA; done
for pair in G0 GB Gargs Gres Gans Gtyp; do report GA1 $pair GA; done
