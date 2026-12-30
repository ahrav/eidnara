#!/bin/bash
# rootsrace.sh <n>: two project directories, one session id, both sessions let through each gate together, <n> times
# on a data root of its own each; one line a run: which twin's session was admitted (its note tool answered "Saved")
# and which was refused ("this session is not open on this route").
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
n="$1"; out="$SCR/ans/rootsrace"; mkdir -p "$out"; facts="$out/facts.tsv"
printf 'run\tA note\tB note\tlineage rows\n' > "$facts"
for i in $(seq 1 "$n"); do
  tag="rr$i"
  H320_ASK=0 H320_KEEP=1 H320_PA=- H320_PB=- H320_DB="$SCR/w/zeta/app" "$TOOLS/duo.sh" "$tag" "$TOOLS/meetings/roots.a.json" "$TOOLS/meetings/roots.b.json" "$TOOLS/meetings/roots-once.sched" > /dev/null 2>&1
  a="$(jq -r '[.[] | select(.tool == "eidnara_note")][0].result | tostring | .[0:60]' "$SCR/ans/$tag/a/main1.out.json" | tr '\n\t' '  ')"
  b="$(jq -r '[.[] | select(.tool == "eidnara_note")][0].result | tostring | .[0:60]' "$SCR/ans/$tag/b/main1.out.json" | tr '\n\t' '  ')"
  rows="$(sqlite3 "file:$SCR/$tag/eidnara/context/store.db?mode=ro" "select group_concat(replace(project_root, '$SCR/w/', ''), ' ') from transform_session_roots where session_id = 'main1'")"
  printf '%s\t%s\t%s\t%s\n' "$tag" "$a" "$b" "$rows" >> "$facts"
  rm -rf "$SCR/$tag" "$SCR/ans/$tag"
done
awk -F'\t' 'NR > 1 { a = ($2 ~ /^Saved/); b = ($3 ~ /^Saved/); if (a && b) both++; else if (a) onlya++; else if (b) onlyb++; else none++ } END { printf "runs=%d both_admitted=%d a_alone=%d b_alone=%d neither=%d\n", NR - 1, both, onlya, onlyb, none }' "$facts" | tee "$out/summary.txt"
