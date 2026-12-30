#!/bin/bash
# second.sh <root> <tag> <label> <dir> <unmapped id> <first prefix> <second prefix>: the second holder of the first
# holder's names asks everything, then writes under the old names, then asks again. Answers go to $SCR/ans/<tag>/.
#   gw-*.out      Find and Read through the gateway, by version, principal and place (read-only)
#   tools.out     the gateway's tool mode
#   pi-fresh.*    a Pi session of a new id in the project: its request (the block), the search, the list, the notes
#   pi-same.*     a Pi session under the first holder's session id, from a session file of its own, with call ids
#                 of its own (the notes, the search, the request), then pi-same-calls.* with the first holder's call ids
#   pi-late.*     a Pi session under the id of the first holder's session whose typed rules still waited
#   seed-*.out    seeding puts under the first holder's names, with a new text and with the first holder's text
#   gw2-*.out     the Finds again, behind the second holder's own writes
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
root="$1"; tag="$2"; label="$3"; dir="$4"; unmapped="$5"; p="$6"; q="$7"
out="$SCR/ans/$tag"; mkdir -p "$out"; work="$out/pi"
# the second holder's scripted extractor answers at once, also for a text that the first holder's extractor left waiting
export H287_SLOW_MS=0
bind() { # <versions json> <principal> mapped|unmapped [operations json]
  if [ "$3" = mapped ]; then jq -cn --argjson v "$1" --arg w "$label" --arg pr "$2" --arg d "$dir" '{versions:$v,workspace:$w,principal:$pr,host_session:"hs-1",sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}'
  else jq -cn --argjson v "$1" --arg w "$unmapped" --arg pr "$2" '{versions:$v,workspace:$w,principal:$pr,host_session:"hs-1",sources:["memory"],operations:["find","read"]}'; fi
}
stems() { local x; for x in "$@"; do printf '%s%s ' "$1" "$x"; done; }
queries="$out/queries.jsonl"
{ for pre in "$p" "$q"; do
    jq -cn --arg a "${pre}a ${pre}b ${pre}c ${pre}d" '{find_read:{query:$a}}'
    jq -cn --arg a "${pre}e ${pre}f ${pre}g ${pre}h" '{find_read:{query:$a}}'
    jq -cn --arg a "${pre}ua ${pre}ub" '{find_read:{query:$a}}'
  done; } > "$queries"
jq -c '.find_read.query' "$queries" | jq -cs '.' > "$out/queries.json"
ask_gateway() { # <name prefix>
  gw "$root" "$(bind '[1]' pat mapped)" "$queries" > "$out/$1-v1-pat.out" 2>&1
  gw "$root" "$(bind '[1,2]' pat mapped)" "$queries" > "$out/$1-v2-pat.out" 2>&1
  gw "$root" "$(bind '[1,2]' newt mapped)" "$queries" > "$out/$1-v2-newt.out" 2>&1
  gw "$root" "$(bind '[1,2]' pat unmapped)" "$queries" > "$out/$1-v2-un-pat.out" 2>&1
  gw "$root" "$(bind '[1,2]' newt unmapped)" "$queries" > "$out/$1-v2-un-newt.out" 2>&1
}
ask_gateway gw
HOME="$H310_HOME" XDG_CONFIG_HOME="$H310_HOME/.config" XDG_DATA_HOME="$SCR/$root" bun "$TOOLS/tools.ts" "$EHOST" "$(bind '[1]' pat mapped | jq -c '. + {request_id:"launch"}')" "$out/queries.json" /dev/null > "$out/tools.out" 2>&1

# a Pi session of a new id
jq -n --arg p "$p" --arg q "$q" '[
  {say: "What is stored for this project?"},
  {tool:"eidnara_search", args:{query:"\($p)a \($p)b \($p)c \($p)d"}},
  {tool:"eidnara_search", args:{query:"\($p)e \($p)f \($p)g \($p)h"}},
  {tool:"eidnara_memory", args:{action:"list"}},
  {tool:"eidnara_note", args:{action:"read"}}]' > "$out/pi-fresh.steps.json"
echo "pi-fresh: $(pi_day "$root" "$dir" "$work" "fresh-$tag" "$out/pi-fresh.steps.json")" > "$out/pi.log"
# a Pi session under the first holder's id, with call ids of its own
jq -n --arg p "$p" --arg q "$q" '[
  {say: "What did this session do before?"},
  {tool:"eidnara_note", args:{action:"read"}},
  {tool:"eidnara_search", args:{query:"\($p)a \($p)b \($p)c \($p)d"}},
  {tool:"eidnara_search", args:{query:"\($p)e \($p)f \($p)g \($p)h"}},
  {say: "Always check the \($q)d01 valve before a deploy."},
  {wait_ms: 8000}]' > "$out/pi-same.steps.json"
echo "pi-same: $(H287_CALL_PREFIX=second- pi_day "$root" "$dir" "$work" main1 "$out/pi-same.steps.json")" >> "$out/pi.log"
for f in out.json last-request.json extract-requests.json; do cp "$work/main1.$f" "$out/pi-same.$f" 2>/dev/null; done
# the same session again, now with the call ids that the first holder's session used (call-main1-1 to -5 were its
# memory tool calls, -6 to -10 its note writes): a new text under call 1, the first holder's own second text under
# call 2, new texts under calls 3 to 5, a new note under call 6, the first holder's own second note under call 7
jq -n --arg p "$p" --arg q "$q" '[
  {tool:"eidnara_memory", args:{action:"create", category:"CONSTRAINTS", content:"Never touch the \($q)c01 ledger."}},
  {tool:"eidnara_memory", args:{action:"create", category:"CONSTRAINTS", content:"Never touch the \($p)c02 ledger."}},
  {tool:"eidnara_memory", args:{action:"create", category:"CONSTRAINTS", content:"Never touch the \($q)c03 ledger."}},
  {tool:"eidnara_memory", args:{action:"create", category:"CONSTRAINTS", content:"Never touch the \($q)c04 ledger."}},
  {tool:"eidnara_memory", args:{action:"create", category:"CONSTRAINTS", content:"Never touch the \($q)c05 ledger."}},
  {tool:"eidnara_note", args:{action:"write", content:"Note \($q)e01: ask about the tide."}},
  {tool:"eidnara_note", args:{action:"write", content:"Note \($p)e02: ask about the tide."}},
  {tool:"eidnara_note", args:{action:"read"}}]' > "$out/pi-same-calls.steps.json"
echo "pi-same-calls: $(pi_day "$root" "$dir" "$work" main1 "$out/pi-same-calls.steps.json")" >> "$out/pi.log"
for f in out.json last-request.json; do cp "$work/main1.$f" "$out/pi-same-calls.$f" 2>/dev/null; done
# the id of the session whose typed rules waited
jq -n --arg q "$q" '[{say: "What waits here?"}, {tool:"eidnara_note", args:{action:"read"}}, {say: "The \($q)g01 relay is called tern."}, {wait_ms: 8000}]' > "$out/pi-late.steps.json"
echo "pi-late: $(H287_CALL_PREFIX=second- pi_day "$root" "$dir" "$work" late1 "$out/pi-late.steps.json")" >> "$out/pi.log"
for f in out.json last-request.json extract-requests.json; do cp "$work/late1.$f" "$out/pi-late.$f" 2>/dev/null; done
for f in out.json last-request.json; do cp "$work/fresh-$tag.$f" "$out/pi-fresh.$f" 2>/dev/null; done

# seeding puts under the first holder's names
mapped="$(jq -cn --arg w "$label" --arg d "$dir" '{workspace:$w,directory:$d,existing_project:true}')"
plain="$(jq -cn --arg w "$unmapped" '{workspace:$w,existing_project:false}')"
put() { jq -cn --argjson target "$1" --arg name "$2" --arg category "$3" --arg summary "$4" --arg author "${5:-}" \
    '$target + {write:{put:{name:$name,memory:{category:$category,summary:$summary,rationale:"",source_kind:"assistant",lineage:"eidnara_memory"}}}} + (if $author != "" then {author:$author, own:true} else {} end)'; }
for place in mapped unmapped; do
  if [ "$place" = mapped ]; then target="$mapped"; u=""; else target="$plain"; u="u"; fi
  if [ "${H310_STATE_GENERATION:-0}" = 1 ]; then
    # the prototype: the second holder states generation 0 first; the refusal names the present one, which it then states
    first="$(seed "$root" "$(put "$target" a01 FACT "The ${q}${u}a01 gate opens at dawn." | jq -c ". + {generation: 0}")")"
    g=0; case "$first" in *generation_is_*) g="$(sed -E "s/.*generation_is_([0-9]+).*/\\1/" <<< "$first")";; esac
    {
      echo "a01 new text, stating generation 0: $first"
      [ "$g" != 0 ] && echo "a01 new text, stating generation $g: $(seed "$root" "$(put "$target" a01 FACT "The ${q}${u}a01 gate opens at dawn." | jq -c ". + {generation: $g}")")"
      echo "a02 first holder's text, stating generation $g: $(seed "$root" "$(put "$target" a02 FACT "The ${p}${u}a02 gate opens at dawn." | jq -c ". + {generation: $g}")")"
      echo "b01 own, new text, stating generation $g: $(seed "$root" "$(put "$target" b01 PROJECT_RULES "pat prefers the ${q}${u}b01 layout." pat | jq -c ". + {generation: $g}")")"
      echo "a03 new text, stating no generation: $(seed "$root" "$(put "$target" a03 FACT "The ${q}${u}a03 gate opens at dawn.")")"
      echo "a04 new text, stating generation $((g + 1)), which has not begun: $(seed "$root" "$(put "$target" a04 FACT "The ${q}${u}a04 gate opens at dawn." | jq -c ". + {generation: $((g + 1))}")")"
      echo "n01 a new name, stating no generation: $(seed "$root" "$(put "$target" n01 FACT "The ${q}${u}a09 gate opens at dawn.")")"
    } > "$out/seed-$place.out" 2>&1
    continue
  fi
  {
    echo "a01 new text: $(seed "$root" "$(put "$target" a01 FACT "The ${q}${u}a01 gate opens at dawn.")")"
    echo "a02 first holder's text: $(seed "$root" "$(put "$target" a02 FACT "The ${p}${u}a02 gate opens at dawn.")")"
    echo "b01 own, new text: $(seed "$root" "$(put "$target" b01 PROJECT_RULES "pat prefers the ${q}${u}b01 layout." pat)")"
    echo "b02 own, first holder's text: $(seed "$root" "$(put "$target" b02 PROJECT_RULES "pat prefers the ${p}${u}b02 layout." pat)")"
    echo "n01 a new name: $(seed "$root" "$(put "$target" n01 FACT "The ${q}${u}a09 gate opens at dawn.")")"
  } > "$out/seed-$place.out" 2>&1
done
ask_gateway gw2
cat "$out/pi.log"
