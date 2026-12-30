#!/bin/bash
# gwrace.sh <root> <rounds> <outdir>: two writes under the same key in the same instant, through the gateway's seeding
# mode. In each round both twins put a memory for the whole workspace under one name (r<i>) with a text of their own;
# both processes spin on one file and start when it appears. One line a round: what each was answered, and what a
# Find and Read as each twin holds afterwards.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
root="$1"; rounds="$2"; out="$3"; dir="$SCR/w/acme/app"; mkdir -p "$out"
mapped="$(jq -cn --arg d "$dir" '{workspace:"acme",directory:$d,existing_project:true}')"
put() { jq -cn --argjson target "$mapped" --arg name "$1" --arg summary "$2" '$target + {write:{put:{name:$name,memory:{category:"FACT",summary:$summary,rationale:"",source_kind:"assistant",lineage:"eidnara_memory"}}}}'; }
touch "$SCR/$root/eidnara/portable-seeding.marker"
printf 'round\tA answered\tB answered\n' > "$out/race.tsv"
for i in $(seq 1 "$rounds"); do
  n="$(printf '%02d' "$i")"; go="$out/go.$n"
  ( while [ ! -e "$go" ]; do :; done; HOME="$H320_HOME" XDG_CONFIG_HOME="$H320_HOME/.config" XDG_DATA_HOME="$SCR/$root" exec "$EHOST" gateway --seed "$(put "r$n" "The mirka$n gate opens at dawn.")" ) > "$out/a.$n" 2>&1 &
  ( while [ ! -e "$go" ]; do :; done; HOME="$H320_HOME" XDG_CONFIG_HOME="$H320_HOME/.config" XDG_DATA_HOME="$SCR/$root" exec "$EHOST" gateway --seed "$(put "r$n" "The dovoa$n gate opens at dawn.")" ) > "$out/b.$n" 2>&1 &
  sleep 0.05; touch "$go"; wait
  printf '%s\t%s\t%s\n' "$n" "$(tr '\n' ' ' < "$out/a.$n" | cut -c1-110)" "$(tr '\n' ' ' < "$out/b.$n" | cut -c1-110)" >> "$out/race.tsv"
  rm -f "$go"
done
printf '%s\n' '{"find_read":{"query":"mirka dovoa","limit":32}}' > "$out/q.jsonl"
gw "$root" "$(jq -cn --arg d "$dir" '{versions:[1,2],workspace:"acme",principal:"ann",host_session:"hs-1",sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}')" "$out/q.jsonl" > "$out/after.out" 2>&1
both=$(awk -F'\t' 'NR>1 && $2 ~ /object_id/ && $3 ~ /object_id/' "$out/race.tsv" | wc -l)
none=$(awk -F'\t' 'NR>1 && $2 !~ /object_id/ && $3 !~ /object_id/' "$out/race.tsv" | wc -l)
aw=$(awk -F'\t' 'NR>1 && $2 ~ /object_id/ && $3 !~ /object_id/' "$out/race.tsv" | wc -l)
bw=$(awk -F'\t' 'NR>1 && $2 !~ /object_id/ && $3 ~ /object_id/' "$out/race.tsv" | wc -l)
echo "rounds=$rounds both_accepted=$both neither=$none a_alone=$aw b_alone=$bw; stored texts: mirka=$(grep -o 'mirka[0-9][0-9] gate' "$out/after.out" | sort -u | wc -l) dovoa=$(grep -o 'dovoa[0-9][0-9] gate' "$out/after.out" | sort -u | wc -l)"
