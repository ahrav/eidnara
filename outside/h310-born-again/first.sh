#!/bin/bash
# first.sh <root> <label> <dir> <unmapped id> <prefix> <session stem>: the first holder of a set of names, with forty
# marked statements in the project at <dir> by eight roads (five each) and ten in the unmapped workspace by two.
# A marker is <prefix><road><nn>; the roads:
#   a  a seeding put that the whole workspace reads        (name a<nn>)
#   b  a seeding put kept for the principal pat            (name b<nn>, author pat, own)
#   c  the memory tool of a Pi session                     (session <stem>main1, call ids call-<session>-<n>)
#   d  a typed rule that capture reads                     (session <stem>main1)
#   e  a session note                                      (session <stem>main1)
#   f  an entry of the to-do list                          (session <stem>main1)
#   g  a typed rule that still waits to be read            (session <stem>late1, ended before the model answered)
#   h  a file that the read tool printed                   (MARKS.md of the project, session <stem>main1)
# The unmapped workspace's markers are <prefix>u<road><nn> for the roads a and b.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
root="$1"; label="$2"; dir="$3"; unmapped="$4"; p="$5"; stem="${6:-}"
work="$SCR/life/$root-$label"; mkdir -p "$work"; log="$work/first.log"; : > "$log"
nn() { printf '%02d' "$1"; }
mapped="$(jq -cn --arg w "$label" --arg d "$dir" '{workspace:$w,directory:$d,existing_project:true}')"
plain="$(jq -cn --arg w "$unmapped" '{workspace:$w,existing_project:false}')"
put() { # <target json> <name> <category> <summary> [author]
  jq -cn --argjson target "$1" --arg name "$2" --arg category "$3" --arg summary "$4" --arg author "${5:-}" \
    '$target + {write:{put:{name:$name,memory:{category:$category,summary:$summary,rationale:"",source_kind:"assistant",lineage:"eidnara_memory"}}}} + (if $author != "" then {author:$author, own:true} else {} end)'
}
for i in 1 2 3 4 5; do
  n="$(nn $i)"
  echo "put a$n mapped: $(seed "$root" "$(put "$mapped" "a$n" FACT "The ${p}a$n gate opens at dawn.")")" >> "$log"
  echo "put b$n mapped: $(seed "$root" "$(put "$mapped" "b$n" PROJECT_RULES "pat prefers the ${p}b$n layout." pat)")" >> "$log"
  echo "put a$n unmapped: $(seed "$root" "$(put "$plain" "a$n" FACT "The ${p}ua$n gate opens at dawn.")")" >> "$log"
  echo "put b$n unmapped: $(seed "$root" "$(put "$plain" "b$n" PROJECT_RULES "pat prefers the ${p}ub$n layout." pat)")" >> "$log"
done
# the file that the read tool prints
if [ ! -f "$dir/MARKS.md" ]; then for i in 1 2 3 4 5; do echo "The ${p}h$(nn $i) beacon stands on the pier."; done > "$dir/MARKS.md"; fi
jq -n --arg p "$p" '
  def nn: if . < 10 then "0\(.)" else "\(.)" end;
  [range(1;6) | {say: "Always check the \($p)d\(nn) valve before a deploy."}]
  + [range(1;6) | {tool:"eidnara_memory", args:{action:"create", category:"CONSTRAINTS", content:"Never touch the \($p)c\(nn) ledger."}, as:"c\(nn)"}]
  + [range(1;6) | {tool:"eidnara_note", args:{action:"write", content:"Note \($p)e\(nn): ask about the tide."}}]
  + [{tool:"todowrite", args:{todos:[range(1;6) | {content:"polish the \($p)f\(nn) hinge", status:"pending", priority:"medium"}]}}]
  + [{tool:"read", args:{path:"MARKS.md"}}]
  + [{wait_ms: 8000}]' > "$work/main1.steps.json"
jq -n --arg p "$p" 'def nn: if . < 10 then "0\(.)" else "\(.)" end; [range(1;6) | {say: "SLOWRULE the \($p)g\(nn) relay is called tern."}]' > "$work/late1.steps.json"
echo "main1: $(pi_day "$root" "$dir" "$work/pi" "${stem}main1" "$work/main1.steps.json")" >> "$log"
echo "late1: $(H287_SLOW_MS=600000 pi_day "$root" "$dir" "$work/pi" "${stem}late1" "$work/late1.steps.json")" >> "$log"
cat "$log"
