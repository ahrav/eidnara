#!/bin/bash
# return-facts.sh <ans dir> <life>...: for each life in which the first holder returned, what its two resumed sessions
# were sent again as messages to read (the typed rules of roads d and g, counted in the `messages` of capture's
# requests alone, apart from `existing_memories`), and what a Find serves afterwards.
set -uo pipefail
dir="$1"; shift
msgs() { # distinct markers <pattern> in the messages of every extraction request of <file>
  jq -r '.[] | (.messages // [])[-1].content | if type == "string" then . else (map(.text // "") | join("")) end | (try (fromjson | .messages | map(.text) | join("\n")) catch "")' "$2" 2>/dev/null | grep -o "$1" | sort -u | wc -l | tr -d ' '
}
n() { grep -o "$1" "$2" 2>/dev/null | sort -u | wc -l | tr -d ' '; }
both() { jq -s "add" "$2/pi-return-main1.extract-requests.json" "$2/pi-return-late1.extract-requests.json" > "$2/.both.json"; msgs "$1" "$2/.both.json"; rm -f "$2/.both.json"; }
printf 'life\tthe 5 rules that capture had read (road d), sent again as messages\tthe 5 rules that waited (road g), sent as messages\trequests (main1, late1)\tserved afterwards: a b c d g\n'
for life in "$@"; do
  d="$dir/$life"
  printf '%s\t%s\t%s\t%s, %s\t%s %s %s %s %s\n' "$life" "$(both 'keshd0[1-5]' "$d")" "$(both 'keshg0[1-5]' "$d")" \
    "$(jq length "$d/pi-return-main1.extract-requests.json")" "$(jq length "$d/pi-return-late1.extract-requests.json")" \
    "$(n 'kesha0[1-5]' "$d/gw-return.out")" "$(n 'keshb0[1-5]' "$d/gw-return.out")" "$(n 'keshc0[1-5]' "$d/gw-return.out")" "$(n 'keshd0[1-5]' "$d/gw-return.out")" "$(n 'keshg0[1-5]' "$d/gw-return.out")"
done
