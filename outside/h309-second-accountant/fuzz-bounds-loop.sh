#!/bin/bash
# Generated runs once more, with bounds that stand at the figures (fuzz-bounds.ts): the scorer's verdicts beside
# the second accountant's.
#   fuzz-bounds-loop.sh <work dir> <first seed> <last seed> [harnesses]
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
runner=$repo/target/debug/examples/eval_runner
work=$1
refused=0
apart=0
figures=0
words=""
for seed in $(seq "$2" "$3"); do
    dir=$work/s$seed
    rm -rf "$dir"
    bun "$here/fuzz.ts" "$dir" "$seed" "${4:-2}" || exit 3
    "$runner" compare-score --run "$dir/records" --labels "$dir/labels.json" --out "$dir/scores.json" > /dev/null 2> "$dir/score.err" || { refused=$((refused + 1)); echo "seed $seed refused: $(head -c 200 "$dir/score.err")"; continue; }
    bun "$here/fuzz-bounds.ts" "$dir" "$seed" || exit 3
    if ! "$runner" compare-score --run "$dir/records" --labels "$dir/labels.json" --thresholds "$dir/thresholds-at-figures.json" --out "$dir/scores2.json" > /dev/null 2> "$dir/score2.err"; then
        refused=$((refused + 1))
        echo "seed $seed refused with its bounds: $(head -c 200 "$dir/score2.err")"
        continue
    fi
    bun "$here/accountant.ts" --records "$dir/records" --labels "$dir/labels.json" --thresholds "$dir/thresholds-at-figures.json" --scores "$dir/scores2.json" --out "$dir/acc" --quiet > "$dir/acc.out" 2>&1
    status=$?
    n=$(sed -n 's/^accountant: \([0-9]*\) figures.*/\1/p' "$dir/acc.out")
    figures=$((figures + ${n:-0}))
    words="$words $(jq -r '.verdicts | [.quality[], .cost[]] | join(" ")' "$dir/scores2.json")"
    if [ "$status" -ne 0 ]; then
        apart=$((apart + 1))
        echo "seed $seed: $(tail -1 "$dir/acc.out")"
    else
        rm -rf "$dir"
    fi
done
echo "seeds $2..$3: $refused refused, $apart with a difference, $figures figures laid side by side; verdicts: $(echo $words | tr ' ' '\n' | sort | uniq -c | tr '\n' ' ')"
