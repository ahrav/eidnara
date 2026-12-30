#!/bin/bash
# put.sh <root> <ws> <dir or -> <name> <summary> [extra top-level members, as ,"author":"alice","own":true]
S=/data/tsw/tmp/h370.YO45xI
root=$1; ws=$2; dir=$3; name=$4; sum=$5; extra=$6
st="{$($S/rig/where.sh "$ws" "$dir")$extra,\"write\":{\"put\":{\"name\":\"$name\",\"memory\":{\"category\":\"${CAT:-FACT}\",\"summary\":\"$sum\",\"rationale\":\"${RAT:-}\",\"source_kind\":\"${SK:-assistant}\",\"lineage\":\"${LIN:-eidnara_memory}\"}}}}"
$S/rig/seedst.sh $root "$ws|$dir|$name" "$st"
