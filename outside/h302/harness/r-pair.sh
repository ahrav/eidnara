#!/bin/bash
# Seat h302, joint R: the published reference client of build A (Bind, Find, Read) at a gateway and daemon of build B.
# Usage: r-pair.sh A B
S=/data/tsw/tmp/h302.eBtHty
A=$1; B=$2
D="$S/d/r-$A-$B"; rm -rf "$D"; mkdir -m 700 "$D"; mkdir -p "$S/out/R"
host() { env -i XDG_DATA_HOME="$D" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$S/bin/$B/eidnara-host" "$@" < /dev/null; }
host start --payload-dir "$S/payload" > /dev/null 2>&1
touch "$D/eidnara/portable-seeding.marker"
for i in $(seq 1 40); do
  out=$(host gateway --seed '{"workspace":"ws-1","existing_project":false,"write":{"put":{"name":"first","memory":{"category":"FACT","summary":"the harbor opens at six","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' 2>&1)
  case "$out" in *store_starting*) sleep 1.5 ;; *) break ;; esac
done
env -i XDG_DATA_HOME="$D" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 timeout 120 "$S/bin/$A/reference_client" ws-1 harbor "$S/bin/$B/eidnara-host" gateway > "$S/out/R/$A-$B.out" 2> "$S/out/R/$A-$B.err" < /dev/null
echo "rc=$?" >> "$S/out/R/$A-$B.out"
host stop > /dev/null 2>&1
rm -rf "$D"
echo "R $A $B done"
