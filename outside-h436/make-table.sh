#!/usr/bin/env bash
# Seat h436: the table of the states of states.sh as Markdown rows, from what each step printed.
# Usage: make-table.sh <results dir of states.sh> <work dir that states.sh was given> <first state> <last state>
set -uo pipefail
RES="$1"; WORK="$2"; FROM="$3"; TO="$4"
HERE="$(cd "$(dirname "$0")" && pwd)"
echo '| State | What stands in the copy | Step that spoke, status | Its line, word for word | File | Arm or cell | Act | Report |'
echo '| --- | --- | --- | --- | --- | --- | --- | --- |'
for d in "$RES"/*/; do
    s=$(basename "$d"); n=${s%%-*}
    [ "$n" -ge "$FROM" ] && [ "$n" -le "$TO" ] || continue
    ss=$(cat "$d/score.status"); rs=$(cat "$d/report.status")
    if [ "$ss" != 0 ]; then step="scoring, $ss"; line=$(cat "$d/score.err")
    elif [ "$rs" = 2 ]; then step="report, 2"; line=$(cat "$d/report.err")
    else step="both, 0"; line=""; fi
    line=$(printf '%s' "$line" | sed "s|$WORK/$s|<run>|g" | tr '\n' ' ')
    [ -n "$line" ] && line="\`$line\`" || line="none"
    read -r _ f c a r < <(awk -F'\t' -v n="$n" '$1==n' "$HERE/table-states.tsv")
    printf '| %s | %s | %s | %s | %s | %s | %s | %s |\n' "$n" "$(cat "$d/what.txt")" "$step" "$line" "$f" "$c" "$a" "$r"
done
