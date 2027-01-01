#!/bin/bash
# Prints one tab-separated row a case from a run log of the seat's test: the case, the answer's words, the log line's
# members without its request id, and its two times. Usage: rows.sh <run log>.
name=; answer=
while IFS= read -r line; do
  case "$line" in
    "CASE   "*) name=${line#CASE   } ;;
    "  ANSWER "*) answer=${line#  ANSWER } ;;
    "  LOG    "*)
      log=${line#  LOG    }
      words=$(printf '%s' "$answer" | jq -r 'if .refusal then "refusal " + .refusal elif .sources then ((.results | length | tostring) + " results; " + ([.sources[] | .outcome + (if .gap then " (" + .gap + ")" else "" end)] | join(", "))) elif .handle then "bound" else .outcome end')
      if [ "$log" = "(no line)" ]; then members="(no line)"; times=""; else
        members=$(printf '%s' "$log" | jq -r '[.outcome, (if .cause then "cause " + .cause else empty end), (if .gap then "gap " + .gap else empty end)] | join(", ")')
        times=$(printf '%s' "$log" | jq -r '(.duration_us | tostring) + " / " + (.wait_us | tostring)')
      fi
      printf '%s\t%s\t%s\t%s\n' "$name" "$words" "$members" "$times" ;;
  esac
done < "$1"
