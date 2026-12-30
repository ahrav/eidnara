#!/bin/bash
# Seat h302, joint D: one seeding statement sent by build A and sent again, byte for byte, by build B on the same root.
# Usage: d-pair.sh A B     prints one line
S=/data/tsw/tmp/h302.eBtHty
A=$1; B=$2
D="$S/d/dup-$A-$B"; rm -rf "$D"; mkdir -m 700 "$D"; mkdir -p "$S/out/D"
host() { local v=$1; shift; env -i XDG_DATA_HOME="$D" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$S/bin/$v/eidnara-host" "$@" < /dev/null; }
seed() {
  local v=$1 statement=$2 out i
  for i in $(seq 1 40); do
    out=$(host "$v" gateway --seed "$statement" 2>&1)
    case "$out" in *store_starting*) sleep 1.5 ;; *) break ;; esac
  done
  printf '%s\n' "$out" | head -1
}
ST='{"workspace":"ws-d","existing_project":false,"write":{"put":{"name":"dup","memory":{"category":"FACT","summary":"the dory is beached above the tide line","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'
host "$A" start --payload-dir "$S/payload" > /dev/null 2>&1
touch "$D/eidnara/portable-seeding.marker"
first=$(seed "$A" "$ST")
again_a=$(seed "$A" "$ST")
host "$A" stop > /dev/null 2>&1
host "$B" start --payload-dir "$S/payload" > /dev/null 2>&1
second=$(seed "$B" "$ST")
found=$( (cd "$S/harness" && timeout 120 bun probe.ts "$S/bin/$B/eidnara-host" "$D" ws-d p-1 '[1]' '["dory beached tide"]') | jq -c '[.finds[0].reads[] | (.content.summary // .outcome)] | length')
host "$B" stop > /dev/null 2>&1
host "$A" start --payload-dir "$S/payload" > /dev/null 2>&1
third=$(seed "$A" "$ST")
found_a=$( (cd "$S/harness" && timeout 120 bun probe.ts "$S/bin/$A/eidnara-host" "$D" ws-d p-1 '[1]' '["dory beached tide"]') | jq -c '[.finds[0].reads[] | (.content.summary // .outcome)] | length')
host "$A" stop > /dev/null 2>&1
same() { [ "$1" = "$2" ] && echo same || echo OTHER; }
echo "$A-$B first_ok=$(printf '%s' "$first" | grep -c object_id) again_by_A=$(same "$first" "$again_a") by_B=$(same "$first" "$second") found_by_B=$found back_by_A=$(same "$first" "$third") found_by_A=$found_a | B said: $(printf '%s' "$second" | cut -c1-90)" > "$S/out/D/$A-$B.txt"
rm -rf "$D"
echo "D $A $B done"
