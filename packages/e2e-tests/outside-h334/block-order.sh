#!/bin/bash
# The order of the rules in the <project-memory> block of the first task's request, for the arm with Eidnara of each run
# that is named, by the statement each line holds: P = the port now (41877), p0 = the port before (52913), L = the limit
# now (48213), l0 = the limit before (30111), o = the other statement (the scheduler lease). Seat h334 (explore, system).
#
#   block-order.sh <run dir> [<run dir> ...]
for age in fresh aged; do
    echo "== $age: runs by the order of the block's lines"
    for dir in "$@"; do
        record=$(ls "$dir"/records/*-"$age"-eidnara.jsonl 2>/dev/null | head -1)
        [ -n "$record" ] && [ -f "$record" ] || continue
        sed -n 2p "$record" | jq -r '.stages.selection.text' | grep '^mem_' |
            awk '{ if ($0 ~ /port will be 41877/) c = "P"; else if ($0 ~ /port is 52913/) c = "p0";
                   else if ($0 ~ /limit is 30111/) c = "l0"; else if ($0 ~ /limit to 48213/) c = "L";
                   else if ($0 ~ /lease duration/) c = "o"; else c = "?"; printf "%s ", c } END { print "" }'
    done | sort | uniq -c | sort -rn
done
