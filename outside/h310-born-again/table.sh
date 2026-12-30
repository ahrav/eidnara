#!/bin/bash
# table.sh <results dir> <life>...: the facts of each life that the table of kind of name by way of ending is written
# from, one line a fact: <life> TAB <kind of name> TAB <question> TAB <what the second holder got>.
set -uo pipefail
dir="$1"; shift
n() { grep -o "$1" "$2" 2>/dev/null | sort -u | wc -l | tr -d ' '; }
words() { # the answer of the k-th tool call of a session's out.json, cut to its first sentence
  jq -r --argjson k "$2" '[.[] | select(.tool != null)][$k].result // "" | tostring | if startswith("{") then (fromjson | "\(.outcome) \(.objectId // "")") else (split("\n")[0]) end' "$1" 2>/dev/null
}
for life in "$@"; do
  d="$dir/$life"; p=kesh; q=vlam
  line() { printf '%s\t%s\t%s\t%s\n' "$life" "$1" "$2" "$3"; }
  line "project path" "first holder's memories found by a version 2 Find and Read as a new principal (roads a c d)" "$(n "${p}a0[1-5]" "$d/gw-v2-newt.out") $(n "${p}c0[1-5]" "$d/gw-v2-newt.out") $(n "${p}d0[1-5]" "$d/gw-v2-newt.out")"
  line "project path" "the same through version 1, and through the tool mode (roads a c d)" "$(n "${p}[acd]0[1-5]" "$d/gw-v1-pat.out") of 15, $(n "${p}[acd]0[1-5]" "$d/tools.out") of 15"
  line "project path" "first holder's markers in the request of a Pi session of a new id, the block among it (roads c d g)" "$(n "${p}c0[1-5]" "$d/pi-fresh.last-request.json") $(n "${p}d0[1-5]" "$d/pi-fresh.last-request.json") $(n "${p}g0[1-5]" "$d/pi-fresh.last-request.json")"
  line "project path" "first holder's waiting rules (road g) that are memories once the second holder's sessions ran" "$(n "${p}g0[1-5]" "$d/gw2-v2-newt.out")"
  line "project path" "first holder's notes, to-do entries and read file in any answer of a session of a new id (roads e f h)" "$(n "${p}[efh]0[1-5]" "$d/pi-fresh.out.json") $(n "${p}[efh]0[1-5]" "$d/pi-fresh.last-request.json")"
  line "workspace id" "first holder's memories found as a new principal (road ua), as pat (roads ua ub)" "$(n "${p}ua0[1-5]" "$d/gw-v2-un-newt.out"); $(n "${p}ua0[1-5]" "$d/gw-v2-un-pat.out") $(n "${p}ub0[1-5]" "$d/gw-v2-un-pat.out")"
  line "principal" "the first pat's own records served to the second pat: project (road b), workspace (road ub)" "$(n "${p}b0[1-5]" "$d/gw-v2-pat.out") $(n "${p}ub0[1-5]" "$d/gw-v2-un-pat.out")"
  line "principal" "the first pat's own records served to another principal, or under version 1" "$(n "${p}b0[1-5]" "$d/gw-v2-newt.out") $(n "${p}ub0[1-5]" "$d/gw-v2-un-newt.out") $(n "${p}b0[1-5]" "$d/gw-v1-pat.out")"
  line "session id" "first session's notes read by a session of the same id (road e)" "$(n "${p}e0[1-5]" "$d/pi-same.out.json")"
  line "session id" "first session's to-do entries and read file in the same id's request (roads f h)" "$(n "${p}[fh]0[1-5]" "$d/pi-same.last-request.json")"
  line "session id" "second holder's typed rules under the two old ids that a Find serves afterwards" "$(n "${q}[dg]01" "$d/gw2-v2-pat.out") of 2"
  line "call id" "memory tool, a new text under the first session's call id (4 calls)" "$(for k in 0 2 3 4; do words "$d/pi-same-calls.out.json" $k; done | sort | uniq -c | sed 's/^ *//' | tr '\n' ';')"
  line "call id" "memory tool, the first session's own text under its call id" "$(words "$d/pi-same-calls.out.json" 1)"
  line "call id" "note write, a new text under the first session's call id" "$(words "$d/pi-same-calls.out.json" 5)"
  line "call id" "note write, the first session's own text under its call id" "$(words "$d/pi-same-calls.out.json" 6)"
  line "call id" "second holder's notes and memory-tool records that exist afterwards" "notes $(n "${q}e0[1-5]" <(jq -r '[.[] | select(.tool != null)][7].result // ""' "$d/pi-same-calls.out.json")) of 1, records $(n "${q}c0[1-5]" "$d/gw2-v2-pat.out") of 4"
  for place in mapped unmapped; do
    while IFS= read -r l; do line "write name ($place)" "${l%%: *}" "$(sed -E 's/^[^:]*: //; s/eidnara-host gateway: seeding //; s/\{"object_id":"(mem_[0-9a-f]{6})[0-9a-f]*","revision":([0-9]+)\}/stored or replayed: \1.. revision \2/' <<< "$l")"; done < "$d/seed-$place.out"
  done
  line "host session" "gateway session ids kept in the two stores" "$(sed -n 's/^gateway session ids in the stores: //p' "$d/rows.txt")"
  line "neighbour" "answers and rows against the base" "$(cut -d: -f2- "$d/neighbour.txt" | tr '\n' ';')"
done
