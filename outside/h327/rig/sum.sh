#!/bin/bash
# One block a telling: sum.sh <cell>...  Each step by name with the values it carried (R: the old decision, M: the correction).
S=/data/tsw/tmp/h327.plUT
for cell in "$@"; do
  echo "=== $cell ($(jq -r '.totalSecs // "unfinished"' $S/out/$cell.json) s)"
  jq -r '.steps[] | "\(.secs)\t\(.step)\t" + ([ (if .readForMemory != null then "read=\(.readForMemory)" else empty end), (if .listHas then "list=\(.listHas)" else empty end), (if .answerHas then "answer=\(.answerHas)" else empty end), (if .requests then "block=\([.requests[].blockHas] | join(","))" + " tool=\([.requests[].toolHas] | join(","))" + " tools=\([.requests[].eidnaraTools|tostring] | join(","))" else empty end), (if .resultHas then "result=\(.resultHas) exit=\(.status)" else empty end) ] | join(" "))' $S/out/$cell.json
done
