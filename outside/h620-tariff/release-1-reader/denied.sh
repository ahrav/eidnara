#!/usr/bin/env bash
# denied.sh <room>: a Read on a binding whose Bind did not list `read`, of a key that was written, of one that was
# retired and of one that never was, on the pinned build of release 1 and on a build of the tip. The contract page at
# the tip says: "For a Find and a Read, `denied` is decided from the binding, the operation and the source's name
# alone, so it is the same answer for a key that was written, one that was retired and one that never was."
# Both daemons run already, each with its seeding marker.
set -u
room=${1:?room}
bin() { if [ "$1" = 1 ]; then echo "$room/c1/build/payload/bin/eidnara-host"; else echo /data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host; fi; }
name() { if [ "$1" = 1 ]; then echo "release 1"; else echo "the tip"; fi; }
under() { c=$1; shift; env -i PATH=/usr/bin:/bin HOME="$c/home" XDG_CONFIG_HOME="$c/config" XDG_DATA_HOME="$c/data" "$@"; }
seed() { under "$room/c$1" "$(bin "$1")" gateway --seed "{\"workspace\":\"ws-d\",\"existing_project\":false,\"write\":$2}" 2>&1 | tail -1; }
put() { seed "$1" "{\"put\":{\"name\":\"$2\",\"memory\":{\"category\":\"FACT\",\"summary\":\"$3\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}"; }
# One gateway of build <who>: a Bind that lists <operations>, then one Read of each key; the answers, ids masked.
reads() {
  who=$1; operations=$2; shift 2
  coproc GW { under "$room/c$who" "$(bin "$who")" gateway 2>/dev/null; }
  printf '{"bind":{"request_id":"b-1","versions":[1],"workspace":"ws-d","principal":"p-1","host_session":"s-1","sources":["memory"],"operations":%s}}\n' "$operations" >&"${GW[1]}"
  read -r -t 20 answer <&"${GW[0]}"
  handle=$(echo "$answer" | grep -o '"handle":"[0-9a-f]*"' | cut -d'"' -f4)
  at=0
  for key in "$@"; do
    at=$((at + 1))
    printf '{"read":{"request_id":"r-%s","handle":"%s","source":"memory","key":"%s","revision":1,"deadline_ms":3000}}\n' "$at" "$handle" "$key" >&"${GW[1]}"
    read -r -t 20 line <&"${GW[0]}"
    echo "  $(echo "$line" | sed 's/"request_id":"r-[0-9]*"/"request_id":"r-N"/; s/mem_[0-9a-f]*/mem_…/g' | cut -c1-200)"
  done
  eval "exec ${GW[1]}>&-"; wait "$GW_PID" 2>/dev/null
}
run=$(date -u +%H%M%S)
for who in 1 2; do
  written=$(put "$who" "gate-$run" "the orchard gate is painted green" | grep -o 'mem_[0-9a-f]*')
  retired=$(put "$who" "well-$run" "the orchard well is capped" | grep -o 'mem_[0-9a-f]*')
  echo "$(name $who): retire answered $(seed "$who" "{\"retire\":{\"memory\":{\"object_id\":\"$retired\",\"revision\":1}}}" | sed 's/mem_[0-9a-f]*/mem_…/g' | cut -c1-120)"
  never=mem_00000000000000000000000000000000
  echo "$(name $who), a binding that lists find and read; the key written, the key retired, a key that never was:"
  reads "$who" '["find","read"]' "$written" "$retired" "$never"
  echo "$(name $who), a binding that lists find alone; the same three keys:"
  reads "$who" '["find"]' "$written" "$retired" "$never"
done
