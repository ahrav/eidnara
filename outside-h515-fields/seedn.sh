#!/usr/bin/env bash
# seat h515: seedn.sh <ROOT> <BUILD> <directory> <workspace> <name prefix> <from> <to>: the memories <from>..<to> of the project at <directory>
# by the seeding statement under a mapped statement, eight at a time; prints how many answers hold an object id
export ROOT=$1 BUILD=$2
. /data/tsw/tmp/h515.PBlvGe/env.sh
dir=$3; ws=$4; pre=$5; from=$6; to=$7
G=$(map "$ws" "$dir")
one() { local st; st=$(jq -c -n --argjson w "$G" --arg n "$pre$1" --argjson m "$(mem "$pre rule $1: slip $1 holds boats of $(( $1 % 9 + 3 )) metres")" '$w + {write:{put:{name:$n,memory:$m}}}'); "$prog" gateway --seed "$st" 2>&1; }
export -f one mem; export G prog pre
out="$S/seedn-$ws-$from-$to.out"; : > "$out"
seq "$from" "$to" | xargs -P 8 -I{} bash -c 'one {}' >> "$out" 2>&1
echo "$ws $from..$to: $(grep -c object_id "$out") answers with an object id, $(grep -vc object_id "$out") other lines [$(date -u +%H:%M:%S)]"
