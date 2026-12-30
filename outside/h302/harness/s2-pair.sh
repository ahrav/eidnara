#!/bin/bash
# Seat h302, joint S2: build A writes memories; build B erases one record and deletes one workspace's memory with its
# own commands (where it has them); A opens the root again. Read by Find and Read at each step, and by a search of the
# data root's files for the erased words.
# Usage: s2-pair.sh A B
S=/data/tsw/tmp/h302.eBtHty
A=$1; B=$2
D="$S/d/e-$A-$B"; O="$S/out/S2/$A-$B"
rm -rf "$D" "$O"; mkdir -p "$O"; mkdir -m 700 "$D"
host() { local v=$1; shift; env -i XDG_DATA_HOME="$D" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$S/bin/$v/eidnara-host" "$@" < /dev/null; }
seed() {
  local v=$1 statement=$2 out i
  for i in $(seq 1 40); do
    out=$(host "$v" gateway --seed "$statement" 2>&1)
    case "$out" in *store_starting*) sleep 1.5 ;; *) break ;; esac
  done
  printf '%s\n' "$out" | head -1
}
put() { # version workspace name summary
  seed "$1" "{\"workspace\":\"$2\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"$3\",\"memory\":{\"category\":\"FACT\",\"summary\":\"$4\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}"
}
probes() { # version tag
  local v=$1 tag=$2
  (cd "$S/harness" && timeout 300 bun probe.ts "$S/bin/$v/eidnara-host" "$D" ws-e p-1 '[1]' '["erased buoy wreck","kept buoy channel"]') > "$O/$tag-ws-e.json" 2> "$O/$tag-ws-e.err"
  (cd "$S/harness" && timeout 300 bun probe.ts "$S/bin/$v/eidnara-host" "$D" ws-d p-1 '[1]' '["deleted ledger night ferries"]') > "$O/$tag-ws-d.json" 2> "$O/$tag-ws-d.err"
}
scan() { # tag
  echo "scan $1 erased-text files: $(grep -r -a -l 'the erased buoy marks the old wreck' "$D" 2>/dev/null | sed "s|$D/||" | tr '\n' ' ')"
  echo "scan $1 deleted-text files: $(grep -r -a -l 'the deleted ledger lists the night ferries' "$D" 2>/dev/null | sed "s|$D/||" | tr '\n' ' ')"
}
{
echo "== A=$A start"; host "$A" start --payload-dir "$S/payload" | cut -c1-120; echo "rc=$?"
touch "$D/eidnara/portable-seeding.marker"
e1=$(put "$A" ws-e e1 "the erased buoy marks the old wreck"); echo "e1 $e1"
e2=$(put "$A" ws-e e2 "the kept buoy marks the channel"); echo "e2 $e2"
d1=$(put "$A" ws-d d1 "the deleted ledger lists the night ferries"); echo "d1 $d1"
probes "$A" a0
echo "== A stop"; host "$A" stop | cut -c1-120
echo "== B=$B start"; host "$B" start --payload-dir "$S/payload" | cut -c1-120
key=$(printf '%s' "$e1" | jq -r '.object_id // empty' 2>/dev/null)
for i in 1 2 3; do
  echo "== B erase-record ($i)"; host "$B" workspace erase-record --workspace ws-e --key "$key" --operator h302 2>&1 | head -4 | cut -c1-600; echo "rc=${PIPESTATUS[0]}"
done
for i in 1 2 3; do
  echo "== B delete-memory ($i)"; host "$B" workspace delete-memory --workspace ws-d --operator h302 2>&1 | head -4 | cut -c1-600; echo "rc=${PIPESTATUS[0]}"
done
probes "$B" b1
scan b1
echo "== B stop"; host "$B" stop | cut -c1-120
echo "== A=$A start again"; host "$A" start --payload-dir "$S/payload" | cut -c1-120
probes "$A" a1
echo "== A sends its first put of e1 again"; echo "e1-again $(put "$A" ws-e e1 "the erased buoy marks the old wreck")"
probes "$A" a2
echo "== A stop"; host "$A" stop | cut -c1-120
scan a2
} > "$O/walk.log" 2>&1
rm -rf "$D"
echo "S2 $A $B done"
