#!/bin/bash
# busy.sh <n>: the neighbour beta of root a works: <n> memories, one seeding put each (seat h370). Prints how many answered with exit 0.
S=/data/tsw/tmp/h370.YO45xI
ok=0
for i in $(seq 1 $1); do
  st="{\"workspace\":\"beta\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"busy-$i\",\"memory\":{\"category\":\"FACT\",\"summary\":\"zqAb9$i the night shift of beta logged crate $i\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}"
  $S/rig/host.sh a gateway --seed "$st" > /dev/null 2>&1 && ok=$((ok+1))
done
echo "beta's puts answered with exit 0: $ok of $1"
