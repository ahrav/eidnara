#!/bin/bash
# requests.sh <answers dir> <A's session> <B's session>: one line for each request that a twin's model was sent:
# the twin, the request's number, the kind (extract for capture's own call, turn for the session's), the last user
# text (40 bytes), and the marks of twin A (mirk) and of twin B (dovo) that the whole request holds.
set -uo pipefail
out="$1"; sa="$2"; sb="$3"
printf 'twin\tn\tkind\tlast user text\tmirk (A)\tdovo (B)\n'
for x in a b; do
  s="$sa"; [ "$x" = b ] && s="$sb"; f="$out/$x/$s.all-requests.json"; [ -f "$f" ] || continue
  n="$(jq 'length' "$f")"; i=0
  while [ "$i" -lt "$n" ]; do
    one="$(jq -c ".[$i]" "$f")"
    kind=turn; case "$(jq -r '.systemPrompt // ""' <<< "$one")" in "Extract durable"*) kind=extract;; esac
    last="$(jq -r '[.messages[]? | select(.role == "user")] | last | (if (.content | type) == "string" then .content else ([.content[]? | .text // ""] | join(" ")) end) // ""' <<< "$one" | tr '\n\t' '  ' | cut -c1-40)"
    a="$(grep -aoE 'mirk[a-z]{1,2}[0-9]{2}' <<< "$one" | sort -u | tr '\n' ' ')"; b="$(grep -aoE 'dovo[a-z]{1,2}[0-9]{2}' <<< "$one" | sort -u | tr '\n' ' ')"
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$x" "$((i + 1))" "$kind" "$last" "${a:--}" "${b:--}"
    i=$((i + 1))
  done
done
