#!/bin/bash
# Outside seat h582: from one session of identifier forms, one line a form: name, class, the answer to it as the key,
# the answer to it as a field, whether a Find gave the key back byte for byte, and the form.
# Usage: forms-table.sh <forms file> <answers.tsv of the session>
forms=$1; answers=$2; n=0
grep -v '^#' "$forms" | while IFS= read -r row; do
  name=${row%% ;; *}; rest=${row#* ;; }; class=${rest%% ;; *}; value=${rest#* ;; }
  n=$((n+1)); nn=$(printf '%02d' "$n")
  word() { grep -P "^$1\t" "$answers" | cut -f4 | jq -r '.outcome // .refusal'; }
  back=$(grep -P "^xk$nn\t" "$answers" | cut -f4 | jq -r '.results[0].key // empty')
  if [ "$(word "k$nn")" != written ]; then same=-; elif [ "$back" = "$value" ]; then same=same; else same=DIFFERS; fi
  found=$(grep -P "^xf$nn\t" "$answers" | cut -f4 | jq -r '.results|length')
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$name" "$class" "$(word "k$nn")" "$(word "f$nn")" "$same" "$found" "$value"
done
