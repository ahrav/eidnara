#!/bin/bash
# put.sh <root> <workspace> <name> <summary> [extra members of the statement as JSON, e.g. '"author":"ana","own":true'] [directory]
# One seeding `put` as the README's section "The contract release's pinned build" gives the statement (seat h482).
S=/data/tsw/tmp/h482.IDlIqV
root=$1; ws=$2; name=$3; summary=$4; extra=${5:-}; dir=${6:-}
touch $S/$root/eidnara/portable-seeding.marker
if [ -n "$dir" ]; then head="\"workspace\":\"$ws\",\"directory\":\"$dir\",\"existing_project\":true"; else head="\"workspace\":\"$ws\",\"existing_project\":false"; fi
[ -n "$extra" ] && head="$head,$extra"
st="{$head,\"write\":{\"put\":{\"name\":\"$name\",\"memory\":{\"category\":\"FACT\",\"summary\":\"$summary\",\"rationale\":\"\",\"source_kind\":\"${KIND:-assistant}\",\"lineage\":\"${LINEAGE:-eidnara_memory}\"}}}}"
exec $S/rig/host.sh $root gateway --seed "$st"
