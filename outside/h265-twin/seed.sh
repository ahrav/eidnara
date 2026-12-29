#!/bin/bash
# seed.sh <root> <label> <dir> <unmapped id>: the gateway's seeding road, the same statements for every workspace.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
root="$1"; label="$2"; dir="$3"; unmapped="$4"
log="$SCR/fill/$root-$label/seed.log"; mkdir -p "$(dirname "$log")"
touch "$SCR/$root/eidnara/portable-seeding.marker"
ev="$(cat "$SCR/fx/EVIDENCE.md")"
# put <target> <name> <category> <summary> [author own]: one seeding put; prints object_id and revision.
put() {
  local target="$1" name="$2" category="$3" summary="$4" author="${5:-}" own="${6:-}" statement
  statement="$(jq -cn --argjson target "$target" --arg name "$name" --arg category "$category" --arg summary "$summary" --arg author "$author" --arg own "$own" \
    '$target + {write:{put:{name:$name,memory:{category:$category,summary:$summary,rationale:"seeded by the fixture",source_kind:"assistant",lineage:"eidnara_memory"}}}} + (if $author != "" then {author:$author, own:($own=="true")} else {} end)')"
  local answer; answer="$(host "$root" gateway --seed "$statement" 2>>"$log")"; echo "put $name: $answer" >> "$log"; echo "$answer"
}
mapped="$(jq -cn --arg w "$label" --arg d "$dir" '{workspace:$w,directory:$d,existing_project:true}')"
plain="$(jq -cn --arg w "$unmapped" '{workspace:$w,existing_project:false}')"
for target in "$mapped" "$plain"; do
  put "$target" s-rule-01 PROJECT_RULES "Commit messages start with the ticket number." >/dev/null
  r2="$(put "$target" s-rule-02 CONFIG_VALUES "The cache volume holds 40 GB.")"
  r3="$(put "$target" s-rule-03 NAMING "The search service is called finch.")"
  put "$target" s-rule-04 ARCHITECTURE "The harbor opens at six and the tide table is the source of truth." >/dev/null
  put "$target" s-rule-05 CONSTRAINTS "No migration runs on a Friday." >/dev/null
  put "$target" s-evidence FINDING "$ev" >/dev/null
  put "$target" s-own-01 PROJECT_RULES "pat prefers tabs in Makefiles." pat true >/dev/null
  # one correction and one retirement, as an integration would send them
  correct="$(jq -cn --argjson target "$target" --argjson pred "$r2" '$target + {write:{correct:{predecessor:$pred,memory:{category:"CONFIG_VALUES",summary:"The cache volume holds 80 GB.",rationale:"seeded by the fixture",source_kind:"assistant",lineage:"eidnara_memory"}}}}')"
  echo "correct s-rule-02: $(host "$root" gateway --seed "$correct" 2>>"$log")" >> "$log"
  retire="$(jq -cn --argjson target "$target" --argjson mem "$r3" '$target + {write:{retire:{memory:$mem}}}')"
  echo "retire s-rule-03: $(host "$root" gateway --seed "$retire" 2>>"$log")" >> "$log"
done
grep -c 'object_id' "$log"
