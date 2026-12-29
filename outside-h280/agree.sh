#!/bin/bash
# Seat h280: second and third runs held against the first. Usage: RUNS=<dir> outside-h280/agree.sh
# A pair agrees where the two runs hold the same calls with the same outcomes; "close" where every end time is within 2 s.
tot=0; same=0; close=0
for suf in r2 tui; do
    for d in "$RUNS"/*-"$suf"/; do
        c=$(basename "$d" "-$suf")
        case $c in *none*) continue ;; esac
        [ -d "$RUNS/$c" ] || continue
        grep -q "^down" "$d/timeline.txt" 2>/dev/null || continue
        a=$(outside-h280/sig.sh "$c" | sed 's/|.*//' | tr ' ' '\n' | grep . | sort)
        b=$(outside-h280/sig.sh "$c-$suf" | sed 's/|.*//' | tr ' ' '\n' | grep . | sort)
        tot=$((tot + 1))
        an=$(echo "$a" | sed 's/@-\?[0-9]*//' | sort)
        bn=$(echo "$b" | sed 's/@-\?[0-9]*//' | sort)
        if [ "$an" = "$bn" ]; then same=$((same + 1)); else echo "OUTCOMES DIFFER $c ($suf)"; continue; fi
        far=$(paste -d' ' <(echo "$a" | sed 's/.*@\(-\?[0-9]*\).*/\1/' | sort -n) <(echo "$b" | sed 's/.*@\(-\?[0-9]*\).*/\1/' | sort -n) | awk '{ d = $1 - $2; if (d < 0) d = -d; if (d > 2) n++ } END { print n + 0 }')
        if [ "$far" = 0 ]; then close=$((close + 1)); else echo "TIMES DIFFER $c ($suf): $far"; fi
    done
done
echo "pairs $tot, same calls and outcomes $same, every time within 2 s $close"
