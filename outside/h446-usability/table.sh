#!/bin/sh
# Seat h446: one row a cell from the packed records (`runs/<cell>/own.tsv`, `status-end.txt`), as a markdown table.
#   outside/h446-usability/table.sh > outside/h446-usability/table.md
# Columns: the cell; the product's own requests at the supplier in their order, runs of equal lines joined (work,
# model, outcome and status, how many, the time of the run's first request); the seconds from the cell's first
# request of its work to the first request of that work that names another model; the counts of the product's own
# account at the cell's end (`/eidnara-status`, "Model calls of Eidnara").
# Work: X reading of messages for memory, S sorting, F fold, A /eidnara-aug's researcher.
# Models: A the list's first (haiku 4.5), B its second (sonnet), C and D a third and fourth, U a name no harness lists.
set -u
here=outside/h446-usability
echo "| Cell | The product's requests at the supplier, in order | Seconds to another model | The product's account at the end |"
echo "|---|---|---|---|"
for d in "$here"/runs/*/; do
    c=$(basename "$d")
    [ -f "$d/own.tsv" ] || continue
    case "$c" in void-*) continue ;; esac
    k=$(echo "$c" | cut -d- -f2)
    case "$k" in X | L | N) main=capture_extraction ;; S) main=judging_run_sorting ;; F) main=history_summarizer_fold ;; A | AC) main=context_researcher ;; *) main=capture_extraction ;; esac
    runs=$(sort -t "$(printf '\t')" -k7,7 "$d/own.tsv" | awk -F'\t' '
        function w(p) { return p == "capture_extraction" ? "X" : p == "judging_run_sorting" ? "S" : p == "history_summarizer_fold" ? "F" : p == "context_researcher" ? "A" : p }
        function o(x) { return x == "cut_by_caller_before_answer" ? "cut" : x }
        { key = w($2) " " $3 " " o($5) ($5 == "refused" ? " " $6 : "") ($5 == "cut_by_caller_before_answer" ? " at " $8 " ms" : "")
          if (key == last) n++
          else { if (last != "") out = out (out == "" ? "" : "; ") last (n > 1 ? " x" n : "") " (" t ")"; last = key; n = 1; t = $7 } }
        END { if (last != "") out = out (out == "" ? "" : "; ") last (n > 1 ? " x" n : "") " (" t ")"; print out }')
    sort -t "$(printf '\t')" -k7,7 "$d/own.tsv" > "$d/own.srt"
    gap=$(awk -F'\t' -v main="$main" '
        function s(t,  a) { split(t, a, ":"); return a[1] * 3600 + a[2] * 60 + a[3] }
        $2 == main { if (first == "") { first = $3; t0 = s($7) } else if ($3 != first && got == "") { got = sprintf("%.1f (%s)", s($7) - t0, $3) } }
        END { print (got == "" ? "none" : got) }' "$d/own.srt")
    acct=$( (tr -d '\r' < "$d/status-end.txt") 2> /dev/null | sed 's/\\n/\n/g' | grep -E '^- (Summaries|Sorting|Reading|Hosted)' | sed -e 's/^- //' -e 's/, as reported by harnesses, for the whole project//' -e 's/, for the whole project//' -e 's/ of this session//' -e 's/, with the model.s reasoning//' -e 's/Reading of messages for memory/Reading/' -e 's/Sorting of memories/Sorting/' -e 's/, [0-9,]* tokens read, [0-9,]* output tokens//' -e 's/\.$//' | tr '\n' ';' | sed 's/;$//; s/;/; /g')
    [ -z "$acct" ] && acct="no row"
    [ -f "$d/status-end.txt" ] || acct="not read"
    echo "| \`$c\` | ${runs:-none} | $gap | $acct |"
done
