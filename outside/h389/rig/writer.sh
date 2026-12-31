#!/bin/bash
# writer.sh <root> <workspace> <tag> <pause seconds>: a neighbour at work: one seeding put after another until
# the file $S/t/writer.stop stands. Prints nothing; counts its puts into $S/t/writer.count.
S=/data/tsw/tmp/h389.lhcnPC
root=$1; ws=$2; tag=$3; pause=$4; n=0; ok=0
rm -f $S/t/writer.stop
while [ ! -e $S/t/writer.stop ]; do
  n=$((n+1))
  st="{\"workspace\":\"$ws\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"$tag-$n\",\"memory\":{\"category\":\"FACT\",\"summary\":\"zq$tag$n the neighbour's ferry leaves at $n\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}"
  if $S/rig/host.sh $root gateway --seed "$st" > /dev/null 2>> $S/t/writer.err; then ok=$((ok+1)); fi
  echo "$n $ok" > $S/t/writer.count
  [ "$pause" != "0" ] && sleep $pause
done
