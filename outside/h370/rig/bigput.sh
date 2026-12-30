#!/bin/bash
# bigput.sh <root> <ws> <n>: one small memory of a large workspace (seat h370), no record kept but failures.
S=/data/tsw/tmp/h370.YO45xI
st="{\"workspace\":\"$2\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"big-$3\",\"memory\":{\"category\":\"FACT\",\"summary\":\"zqBIG$3 crate $3 of the big workspace stands in row $3\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}"
for try in 1 2 3 4 5; do
  out=$($S/rig/host.sh $1 gateway --seed "$st" 2>&1) && exit 0
  sleep 0.2
done
echo "$3 $out" >> $S/out/bigput-failures.txt
