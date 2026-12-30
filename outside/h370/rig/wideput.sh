#!/bin/bash
# wideput.sh <root> <ws> <n> <bytes>: one memory of about <bytes> bytes of text, its seeding statement given in parts of
# 100,000 bytes behind a --seed each, as the README has a statement past 131,071 bytes given (seat h370).
S=/data/tsw/tmp/h370.YO45xI
root=$1; ws=$2; n=$3; bytes=$4
text=$(head -c $bytes < /dev/zero | tr '\0' 'w')
printf '{"workspace":"%s","existing_project":false,"write":{"put":{"name":"wide-%s","memory":{"category":"FACT","summary":"zqWIDE%s %s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$ws" "$n" "$n" "$text" > $S/t/wide.json
rm -f $S/t/wide.part.*; split -b 100000 $S/t/wide.json $S/t/wide.part.
args=(); for p in $S/t/wide.part.*; do args+=(--seed "$(cat $p)"); done
$S/rig/host.sh $root gateway "${args[@]}" 2>&1 | cut -c1-160
