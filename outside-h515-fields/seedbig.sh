#!/usr/bin/env bash
# seat h515: seedbig.sh <from> <to>: the memories <from>..<to> of the project gamma on the data root kbig, four at a time, by the seeding statement
export ROOT=kbig
. /data/tsw/tmp/h515.PBlvGe/env.sh
G=$(map ws-gamma "$S/pbig/gamma")
one() { local st; st=$(jq -c -n --argjson w "$G" --arg n "g$1" --argjson m "$(mem "gamma rule $1: quay $1 holds containers stacked $(( $1 % 7 + 2 )) high")" '$w + {write:{put:{name:$n,memory:$m}}}'); host gateway --seed "$st" 2>&1; }
export -f one mem map host; export G prog S
seq "$1" "$2" | xargs -P 4 -I{} bash -c 'one {}' >> "$S/seedbig-$1-$2.out" 2>&1
echo "done $1..$2 at $(date -u +%H:%M:%S): $(grep -c object_id "$S/seedbig-$1-$2.out") answers with an object id" >> "$S/seedbig.done"
