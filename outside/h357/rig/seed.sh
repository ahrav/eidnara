#!/bin/bash
# seed.sh <root> <workspace id> <directory or -> <count> <tag>: <count> memories by the README's seeding statement.
S=/data/tsw/tmp/h357.yZYnu0
root=$1; ws=$2; dir=$3; n=$4; tag=$5
case $root in c) D=$S/home/.local/share;; *) D=$S/$root;; esac
touch $D/eidnara/portable-seeding.marker
for i in $(seq 1 $n); do
  if [ "$dir" = "-" ]; then where='"existing_project":false'; else where="\"directory\":\"$dir\",\"existing_project\":true"; fi
  st="{\"workspace\":\"$ws\",$where,\"write\":{\"put\":{\"name\":\"$tag-$i\",\"memory\":{\"category\":\"FACT\",\"summary\":\"zq$tag$i the harbor of $tag opens at $i\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}"
  out=$($S/rig/host.sh $root gateway --seed "$st" 2>&1); rc=$?
  echo "$root $tag-$i rc=$rc $out"
done
