#!/usr/bin/env bash
# Outside seat h452: every state of kit.ts through `--plan`, a trial, the scoring step and the report.
# Usage: slips.sh <work that kit.ts filled> <results dir>
# For each state it keeps plan.txt, run.log, the records, scores.json and report.md under <results>/<state>/ and
# removes the arms' data. It writes <results>/table.tsv from the steps' own lines.
set -uo pipefail
WORK="$(realpath "$1")"; RES="$2"; mkdir -p "$RES"; RES="$(realpath "$RES")"
HERE="$(cd "$(dirname "$0")" && pwd)"
export PATH=/opt/node/line-24/bin:$PATH
cd "$HERE/../packages/e2e-tests" || exit 1
figures() { # report.md -> "fresh none,keyed | aged none,keyed" of one row of the score tables
    grep "^| $1 |" "$2" | sed 's/^| [a-z_]* | //; s/ |$//; s/ | /, /' | paste -sd'|' | sed 's/|/ ; /'
}
printf 'state\twhat\tplan\tstatus\tlines of the command\tfresh against aged\tcorrectness (fresh none, keyed ; aged none, keyed)\tstale_answers\tmissed_evidence\tlost (keyed)\treport lines other than the base\n' > "$RES/table.tsv"
for dir in "$WORK"/*/; do
    name="$(basename "$dir")"; out="$RES/$name"; rm -rf "$out" "$dir/out"; mkdir -p "$out"
    cp "$dir"/{workflow,labels,truth}.json "$dir/what.txt" "$out/"
    bun ../../outside-h452/run.ts "$dir" --plan > "$out/plan.txt" 2> "$out/plan.err"; planstatus=$?
    bun ../../outside-h452/run.ts "$dir" > "$out/run.log" 2>&1; status=$?
    [ -d "$dir/out/records" ] && cp -r "$dir/out/records" "$out/records"
    [ -f "$dir/out/scores.json" ] && cp "$dir/out/scores.json" "$out/"
    [ -f "$dir/out/report/report.md" ] && cp "$dir/out/report/report.md" "$out/"
    [ -f "$dir/out/work.json" ] && cp "$dir/out/work.json" "$out/"
    rm -rf "$dir/out" "$dir/bin"
    plan="as the base"; cmp -s "$out/plan.txt" "$RES/B00-base/plan.txt" || plan="$(tr '\n' '/' < "$out/plan.txt" | sed 's|/$||')"
    [ "$planstatus" -ne 0 ] && plan="status $planstatus: $(tr '\n' ' ' < "$out/plan.err" | cut -c1-300)"
    # What the command itself said: its lines but the wrapper's, the two steps' JSON lines and the bundles' build.
    said="$(grep -v '^h452 run:\|^{"scores"\|^{"no_gate"' "$out/run.log" | tr '\n\t' '  ' | sed "s|$WORK|<W>|g" | cut -c1-400)"
    if [ -f "$out/report.md" ]; then
        ages="$(grep 'fresh against aged' "$out/report.md" | sed 's/^- h452-own, fresh against aged: //')"
        corr="$(figures correctness "$out/report.md")"; stale="$(figures stale_answers "$out/report.md")"
        missed="$(figures missed_evidence "$out/report.md" | sed 's/, unseen_inputs 0//g')"
        lost="$(grep '^| lost |' "$out/report.md" | awk -F' [|] ' '{print $3}' | sed 's/ |$//; s/, [a-z_]* 0//g; s/^[a-z_]* 0, //' | paste -sd';')"
        # The report's lines that are not the base's, without the lines that hold digests, times and sizes.
        strip() { grep -v '^- build:\|^- start:\|^- binaries:\|^- evidence:\|^- time:\|^| latency\|^| tokens\|^| index_upkeep\|scripted work turns\|^- checkout:' "$1"; }
        other="$(diff <(strip "$RES/B00-base/report.md") <(strip "$out/report.md") | grep -c '^>')"
    else
        ages="-"; corr="-"; stale="-"; missed="-"; lost="-"; other="no report"
    fi
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$name" "$(cat "$out/what.txt")" "$plan" "$status" "$said" "$ages" "$corr" "$stale" "$missed" "$lost" "$other" >> "$RES/table.tsv"
done
echo "slips.sh: $(($(wc -l < "$RES/table.tsv") - 1)) states in $RES/table.tsv"
