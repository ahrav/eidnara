#!/bin/bash
# correct.sh <root> <ws> <dir or -> <label> <object_id> <revision> <summary> [extra]
S=/data/tsw/tmp/h370.YO45xI
root=$1; ws=$2; dir=$3; label=$4; oid=$5; rev=$6; sum=$7; extra=$8
st="{$($S/rig/where.sh "$ws" "$dir")$extra,\"write\":{\"correct\":{\"predecessor\":{\"object_id\":\"$oid\",\"revision\":$rev},\"memory\":{\"category\":\"${CAT:-FACT}\",\"summary\":\"$sum\",\"rationale\":\"${RAT:-}\",\"source_kind\":\"${SK:-assistant}\",\"lineage\":\"${LIN:-eidnara_memory}\"}}}}"
$S/rig/seedst.sh $root "$ws|$dir|correct:$label" "$st"
