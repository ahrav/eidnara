#!/bin/bash
# Lays the scorer, the report and the second accountant side by side on generated runs.
#   fuzz-loop.sh <work dir> <first seed> <last seed> [harnesses] [tasks]
# It prints one line a seed that the scorer or the report refused or on which a cell differs, and a count at the end.
# Where the report step refuses the scores of its own scorer, the accountant is laid beside the scores alone.
# The directory of a seed with a difference or a refusal is kept.
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
runner=$repo/target/debug/examples/eval_runner
work=$1
refused=0
unreported=0
apart=0
figures=0
for seed in $(seq "$2" "$3"); do
    dir=$work/s$seed
    rm -rf "$dir"
    bun "$here/fuzz.ts" "$dir" "$seed" "${4:-2}" ${5:+"$5"} || exit 3
    if ! "$runner" compare-score --run "$dir/records" --labels "$dir/labels.json" --thresholds "$dir/thresholds.json" --out "$dir/scores.json" > "$dir/score.out" 2> "$dir/score.err"; then
        refused=$((refused + 1))
        echo "seed $seed refused by compare-score: $(head -c 300 "$dir/score.err")"
        continue
    fi
    report=(--report "$dir/report/report.md")
    if ! "$runner" compare-report --run "$dir" --scores "$dir/scores.json" --out "$dir/report" > "$dir/report.out" 2> "$dir/report.err"; then
        unreported=$((unreported + 1))
        echo "seed $seed refused by compare-report: $(head -c 300 "$dir/report.err")"
        report=()
    fi
    bun "$here/accountant.ts" --records "$dir/records" --labels "$dir/labels.json" --thresholds "$dir/thresholds.json" --scores "$dir/scores.json" "${report[@]}" --out "$dir/acc" --quiet > "$dir/acc.out" 2>&1
    status=$?
    n=$(sed -n 's/^accountant: \([0-9]*\) figures.*/\1/p' "$dir/acc.out")
    figures=$((figures + ${n:-0}))
    if [ "$status" -ne 0 ]; then
        apart=$((apart + 1))
        echo "seed $seed: $(tail -1 "$dir/acc.out")"
    elif [ "${#report[@]}" -gt 0 ]; then
        rm -rf "$dir"
    fi
done
echo "seeds $2..$3: $refused refused, $unreported with scores that the report step refused, $apart with a difference, $figures figures laid side by side"
