#!/bin/bash
# retire.sh <root> <ws> <dir or -> <label> <object_id> <revision> [extra]
S=/data/tsw/tmp/h370.YO45xI
root=$1; ws=$2; dir=$3; label=$4; oid=$5; rev=$6; extra=$7
st="{$($S/rig/where.sh "$ws" "$dir")$extra,\"write\":{\"retire\":{\"memory\":{\"object_id\":\"$oid\",\"revision\":$rev}}}}"
$S/rig/seedst.sh $root "$ws|$dir|retire:$label" "$st"
