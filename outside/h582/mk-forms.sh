#!/bin/bash
# Outside seat h582: writes the case file of the identifier forms. Each form of forms.txt is handed in once as the key
# (case kNN, with one plain field) and once as a field (case fNN, under a plain key); each pair of pairs.txt is handed in
# as two fields side by side (case pNN); then one Find asks for the marker of each. Usage: mk-forms.sh <out.tsv> [forms file] [pairs file] [workspace]
set -eu
here=$(cd "$(dirname "$0")" && pwd); out=$1; forms=${2:-$here/forms.txt}; pairs=${3:-$here/pairs.txt}; ws=${4:-ws-i}
c() { printf '%s\t%s\t%s\n' "$1" "$2" "$3"; }
wr() { jq -c -n --argjson form "$1" '{write:({request_id:"@ID@",handle:"@H@",source:"host_references",write_id:"w-@ID@",deadline_ms:5000}+$form)}'; }
rf() { k=$1; shift; jq -c -n --arg k "$k" '{refer:{key:$k,revision:1,order:1,fields:$ARGS.positional}}' --args "$@"; }
find_() { printf '{"find":{"request_id":"@ID@","handle":"@H@","query":"%s","sources":["host_references"],"limit":8,"deadline_ms":5000}}' "$1"; }
{
c bi "bound: version 2, a workspace of its own" '{"bind":{"request_id":"@ID@","versions":[2],"workspace":"'"$ws"'","principal":"p-1","host_session":"s-@ID@","sources":["memory","host_references"],"operations":["find","read","write","end"]}}'
n=0
grep -v '^#' "$forms" | while IFS= read -r row; do
  name=${row%% ;; *}; rest=${row#* ;; }; class=${rest%% ;; *}; value=${rest#* ;; }
  n=$((n+1)); nn=$(printf '%02d' "$n")
  c "k$nn" "$class key $name" "$(wr "$(rf "$value" "ledger mkk$nn")")"
  c "f$nn" "$class field $name" "$(wr "$(rf "doc/f$nn" "$value" "ledger mkf$nn")")"
done
n=0
grep -v '^#' "$pairs" | while IFS= read -r row; do
  first=${row%% ;; *}; second=${row#* ;; }
  n=$((n+1)); nn=$(printf '%02d' "$n")
  c "p$nn" "A pair $first | $second" "$(wr "$(rf "doc/p$nn" "$first" "$second" "ledger mkp$nn")")"
done
n=0
grep -v '^#' "$forms" | while IFS= read -r row; do
  n=$((n+1)); nn=$(printf '%02d' "$n")
  c "xk$nn" "Find of the marker of k$nn" "$(find_ "mkk$nn")"
  c "xf$nn" "Find of the marker of f$nn" "$(find_ "mkf$nn")"
done
n=0
grep -v '^#' "$pairs" | while IFS= read -r row; do
  n=$((n+1)); nn=$(printf '%02d' "$n")
  c "xp$nn" "Find of the marker of p$nn" "$(find_ "mkp$nn")"
done
} > "$out"
