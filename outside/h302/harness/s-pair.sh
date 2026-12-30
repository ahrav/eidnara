#!/bin/bash
# Seat h302, joint S: a data root that build A writes, that build B opens, reads and writes, and that A opens again.
# Usage: s-pair.sh A B        (names of versions.txt)
S=/data/tsw/tmp/h302.eBtHty
A=$1; B=$2
D="$S/d/s-$A-$B"; O="$S/out/S/$A-$B"
rm -rf "$D" "$O"; mkdir -p "$O"; mkdir -m 700 "$D"
host() { local v=$1; shift; env -i XDG_DATA_HOME="$D" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$S/bin/$v/eidnara-host" "$@" < /dev/null; }
seed() { # version, statement; prints the answer
  local v=$1 statement=$2 out i
  for i in $(seq 1 40); do
    out=$(host "$v" gateway --seed "$statement" 2>&1)
    case "$out" in *store_starting*) sleep 1.5 ;; *) break ;; esac
  done
  printf '%s\n' "$out"
}
put() { # version name summary extra-members
  seed "$1" "{\"workspace\":\"ws-s\",\"existing_project\":false$4,\"write\":{\"put\":{\"name\":\"$2\",\"memory\":{\"category\":\"FACT\",\"summary\":\"$3\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}"
}
QUERIES='["harbor lantern","ferry","lighthouse keeper","tide table","gate closes","bell rings","doused"]'
probes() { # version tag
  local v=$1 tag=$2 p vs name
  for p in p-1 p-2; do
    for vs in '[1]' '[1,2]'; do
      name=$( [ "$vs" = '[1]' ] && echo v1 || echo v12 )
      (cd "$S/harness" && timeout 300 bun probe.ts "$S/bin/$v/eidnara-host" "$D" ws-s "$p" "$vs" "$QUERIES") > "$O/$tag-$p-$name.json" 2> "$O/$tag-$p-$name.err"
    done
  done
}
{
echo "== A=$A start"; host "$A" start --payload-dir "$S/payload"; echo "rc=$?"
touch "$D/eidnara/portable-seeding.marker" 2>/dev/null || echo "no marker directory"
echo "== A seeds"
m1=$(put "$A" m1 "the harbor lantern is lit at dusk" ""); echo "m1 $m1"
m2=$(put "$A" m2 "the ferry leaves at eight" ""); echo "m2 $m2"
id=$(printf '%s' "$m2" | jq -r '.object_id // empty' 2>/dev/null); rev=$(printf '%s' "$m2" | jq -r '.revision // empty' 2>/dev/null)
echo "m2c $(seed "$A" "{\"workspace\":\"ws-s\",\"existing_project\":false,\"write\":{\"correct\":{\"predecessor\":{\"object_id\":\"$id\",\"revision\":$rev},\"memory\":{\"category\":\"FACT\",\"summary\":\"the ferry leaves at nine\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}")"
m3=$(put "$A" m3 "the lighthouse keeper sleeps past noon" ""); echo "m3 $m3"
id=$(printf '%s' "$m3" | jq -r '.object_id // empty' 2>/dev/null); rev=$(printf '%s' "$m3" | jq -r '.revision // empty' 2>/dev/null)
echo "m3r $(seed "$A" "{\"workspace\":\"ws-s\",\"existing_project\":false,\"write\":{\"retire\":{\"memory\":{\"object_id\":\"$id\",\"revision\":$rev}}}}")"
echo "m4 $(put "$A" m4 "a private tide table hangs in the cabin of p-1" ',"author":"p-1","own":true')"
echo "m5 $(put "$A" m5 "the gate closes at ten by the word of p-1" ',"author":"p-1"')"
probes "$A" a0
echo "== A stop"; host "$A" stop; echo "rc=$?"
echo "== B=$B start"; host "$B" start --payload-dir "$S/payload"; echo "rc=$?"
echo "== B status"; host "$B" status; echo "rc=$?"
probes "$B" b0
echo "== B seeds"
echo "mB $(put "$B" mB "the bell rings twice at the turn" "")"
id=$(printf '%s' "$m1" | jq -r '.object_id // empty' 2>/dev/null)
echo "m1c $(seed "$B" "{\"workspace\":\"ws-s\",\"existing_project\":false,\"write\":{\"correct\":{\"predecessor\":{\"object_id\":\"$id\",\"revision\":1},\"memory\":{\"category\":\"FACT\",\"summary\":\"the harbor lantern is doused at dawn\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}")"
echo "mB4 $(put "$B" mB4 "a second private tide table of p-1 written later" ',"author":"p-1","own":true')"
probes "$B" b1
echo "== B stop"; host "$B" stop; echo "rc=$?"
echo "== A=$A start again"; host "$A" start --payload-dir "$S/payload"; echo "rc=$?"
echo "== A status"; host "$A" status; echo "rc=$?"
probes "$A" a1
echo "== A stop"; host "$A" stop; echo "rc=$?"
} > "$O/walk.log" 2>&1
grep -h -i 'store open failed\|baseline\|refus\|foreign\|unsupported' "$D/.eidnara-coordination/eidnara.log" 2>/dev/null | cut -c1-400 | head -40 > "$O/log-lines.txt"
ls -la "$D/eidnara/context" > "$O/context-ls.txt" 2>&1
rm -rf "$D"
echo "S $A $B done"
