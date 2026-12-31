#!/usr/bin/env bash
# Seat h436: for each state of states.sh behind which a report stands, holds the combinations that the report's
# section "What ran" names as ran against the records that stood in the state's directory, for the report's workflow.
# Prints one line a state: the state, the count of records, the count named as ran, and `same` or `differs`.
# Usage: check-ran.sh <results dir of states.sh>
set -uo pipefail
RES="$1"
for d in "$RES"/*/; do
    s=$(basename "$d"); [ -f "$d/report.md" ] || continue
    w=$(sed -n 's/^- workflow of this report: //p' "$d/report.md")
    awk -F'\t' -v w="$w" '$2==w{print $1"\t"$3"\t"$4}' "$d/records-that-stand.tsv" | sort > "$d/.stand"
    grep '^- .*: ran: ' "$d/report.md" | while IFS= read -r line; do
        cell="${line%%: ran: *}"; cell="${cell#- }"; h="${cell%%, *}"; age="${cell##*, }"
        ran="${line#*: ran: }"; ran="${ran%%;*}"
        printf '%s\n' "$ran" | grep -o '`[a-z_]*`' | tr -d '`' | while read -r m; do printf '%s\t%s\t%s\n' "$h" "$age" "$m"; done
    done | sort > "$d/.named"
    if cmp -s "$d/.stand" "$d/.named"; then verdict=same; else verdict=differs; fi
    printf '%s\t%s\t%s\t%s\n' "$s" "$(wc -l < "$d/.stand")" "$(wc -l < "$d/.named")" "$verdict"
    rm -f "$d/.stand" "$d/.named"
done
