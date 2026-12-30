#!/bin/bash
# marks.sh <file>: how many of each workspace's made-up words a file holds (seat h370).
f=$1
c() { grep -o -E "$2" "$f" | sort -u | wc -l | tr -d '\n'; printf ' %s; ' "$1"; }
printf '%s bytes, %s lines: ' "$(stat -c %s "$f")" "$(wc -l < "$f")"
c "of alpha (root a)" 'zqAa[01][0-9](v[0-9])?|zqAalpha00|zqAa16rat'; c "shared sentence" 'zqSHARED15'; c "of beta" 'zqAb[0-9]+'; c "of the project p/alpha" 'zqApa[0-9]+'; c "of the project p/beta" 'zqApb[0-9]+'; c "of alpha-2" 'zqAa2[0-9]+'; c "of Alpha" 'zqAA[0-9]+'; c "of root b" 'zqB[a-z]+[0-9]+'
c "neighbours' keys" "$(grep -E '^a (beta|alpha-2|Alpha)\||^a (alpha|beta)\|/|^b ' /data/tsw/tmp/h370.YO45xI/out/keys.txt | grep -o 'mem_[0-9a-f]*' | sort -u | paste -sd'|')"
echo
