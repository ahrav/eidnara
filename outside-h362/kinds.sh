#!/usr/bin/env bash
# Pairs whose first result differs in its kind of content at one length (outside seat h362): does anything that is
# kept follow what kind of text a transient result was?
# usage: H362_BIN=<test binary> H362_OUT=<directory> kinds.sh HARNESS
set -euo pipefail
h=$1
run=~/research/outside/h362/run.sh
S=$(cat ~/research/outside/scratch-path.txt); OUT=${H362_OUT:-$S/out}
R2="copper kettle hums beside the north stair"; R3="granite whistle borrows a slow umbrella"
BE="hollow comet paints the winter ladder"
AN="The vault holds nine coins, the ledger agrees."; RE="I weigh the two counts against each other."
L='["vault"]'
one() { $run $h-$1 $h "$L" "$2" "$R2" "$R3" "$BE" true "$AN" "$RE"; }
pad() { printf '%-*s' "$1" "$2" | tr ' ' 'x'; }
plain() { local words="amber lantern folds seven quiet maps and then some more words follow here until the line is long enough for it"; echo "${words:0:$1}"; }
for n in 1 2 3 4 5; do one KA$n "$(plain 38)"; done
one Kkey  "AKIAIOSFODNN7EXAMPLE is the access key"
one Kjson '{"balance": 1200, "owner": "amber xy"}'
one Kpath "crates/daemon/src/transient.rs:42 here"
one Kurl  "https://example.com/vault/coins?id=712"
one Kdate "meeting moved to 2027-03-14T09:30:00Z."
one Khex  "9e3cff10a6cf0c49c3122eb37676d5d3390ab9"
one Klines "$(printf 'amber\nlantern\nfolds\nseven\nquiet\nmaps a')"
one Kmail "write to amber.lantern@example.org now"
one Kempty ""
cd "$OUT"; export LC_ALL=C
for f in $h-K*.tsv; do ~/research/outside/h362/norm.sh "$f" > "${f%.tsv}.set"; done
~/research/outside/h362/mask.sh $h-KA[1-5].set > $h-KA.mask
short() { cut -f1 "$1" | sed -E 's/\/[0-9]+/\/N/g; s/^.*(store\.db|kernel\.sqlite)://' | sort -u | tr '\n' ' '; }
for other in KA2 Kkey Kjson Kpath Kurl Kdate Khex Klines Kmail Kempty; do
  ~/research/outside/h362/flows.sh $h-KA1.set $h-$other.set $h-KA.mask > $h-KA1-$other.flows || true
  printf '%s\tKA1\t%s\t%s keys\t%s lines\t%s prompt lines\t%s\n' $h $other "$(cut -f1 $h-KA1-$other.flows | sort -u | wc -l)" "$(wc -l < $h-KA1-$other.flows)" \
    "$(diff $h-KA1.prompts.txt $h-$other.prompts.txt | grep -c '^[<>]' || true)" "$(short $h-KA1-$other.flows)"
done
