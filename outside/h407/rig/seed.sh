#!/bin/bash
# seed.sh <root> <workspace id> <directory or -> <count> <tag>: <count> memories by the README's seeding statement.
# Each memory's sentence holds the made-up word zq<tag><i>, so a count of zq<tag> in a file counts that workspace's text.
S=/data/tsw/tmp/h407.idhBxC
root=$1; ws=$2; dir=$3; n=$4; tag=$5
touch $S/$root/eidnara/portable-seeding.marker
for i in $(seq 1 $n); do
  if [ "$dir" = "-" ]; then where='"existing_project":false'; else where="\"directory\":\"$dir\",\"existing_project\":true"; fi
  st="{\"workspace\":\"$ws\",$where,\"write\":{\"put\":{\"name\":\"$tag-$i\",\"memory\":{\"category\":\"FACT\",\"summary\":\"zq$tag$i the harbor of $tag opens at $i\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}"
  out=$($S/rig/host.sh $root gateway --seed "$st" 2>&1); rc=$?
  echo "$root $ws $tag-$i rc=$rc $out"
done
