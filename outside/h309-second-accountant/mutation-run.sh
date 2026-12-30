#!/bin/bash
# For each planted defect of mutants.ts: the repository's own tests of the crate, then the second accountant
# (the scorer and the report rebuilt with the defect, laid beside accountant.ts on generated runs and on run-r1).
#   mutation-run.sh <work dir> [seeds, default 60] [names...]
# It writes <work dir>/mutation.tsv and leaves the checkout's sources as they were.
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
work=$1
seeds=${2:-60}
shift 2
names=${*:-$(bun "$here/mutants.ts" list)}
runner=$repo/target/debug/examples/eval_runner
mkdir -p "$work"
cd "$repo" || exit 3
printf 'mutant\twhat is wrong\tthe crate'"'"'s own tests: failed of run\tfailing test files\tsecond accountant: generated seeds apart of %s\tcells apart on run-r1\n' "$seeds" > "$work/mutation.tsv"
for name in $names; do
    git checkout -q -- crates/eval-core/src
    bun "$here/mutants.ts" apply "$name" > "$work/$name.apply" 2>&1 || { echo "$name: not applied"; continue; }
    what=$(bun "$here/mutants.ts" what "$name")
    cargo test -p eval-core --locked --no-fail-fast > "$work/$name.tests.log" 2>&1
    failed=$(grep -c '^test .* \.\.\. FAILED' "$work/$name.tests.log")
    ran=$(grep '^test result' "$work/$name.tests.log" | awk '{n += $4 + $6} END {print n + 0}')
    files=$(grep -B 400 '^test result: FAILED' "$work/$name.tests.log" | grep 'Running' | sed -E 's/.*Running (unittests )?([^ ]+).*/\2/' | sort -u | tr '\n' ' ')
    grep -q 'could not compile' "$work/$name.tests.log" && failed="does not compile"
    if cargo build -p daemon --example eval_runner --features eval-runner --locked > "$work/$name.build.log" 2>&1; then
        rm -rf "$work/$name.fz"
        line=$("$here/fuzz-loop.sh" "$work/$name.fz" 1 "$seeds" | tail -1)
        apart=$(echo "$line" | sed -E 's/.* ([0-9]+) with a difference.*/\1/')
        refused=$(echo "$line" | sed -E 's/.*: ([0-9]+) refused.*/\1/')
        rm -rf "$work/$name.r1" && mkdir -p "$work/$name.r1"
        r1=$here/run-r1
        "$runner" compare-score --run "$r1/records" --labels "$r1/labels.json" --thresholds "$r1/thresholds.json" --out "$work/$name.r1/scores.json" > /dev/null 2>&1
        cp -r "$r1/records" "$work/$name.r1/records"
        "$runner" compare-report --run "$work/$name.r1" --scores "$work/$name.r1/scores.json" --out "$work/$name.r1/report" > /dev/null 2>&1
        report=(); [ -f "$work/$name.r1/report/report.md" ] && report=(--report "$work/$name.r1/report/report.md")
        cells=$(bun "$here/accountant.ts" --records "$r1/records" --labels "$r1/labels.json" --thresholds "$r1/thresholds.json" --scores "$work/$name.r1/scores.json" "${report[@]}" --quiet | sed -E 's/.* ([0-9]+) cells different/\1/')
        rm -rf "$work/$name.fz" "$work/$name.r1"
    else
        apart="does not compile"; cells="-"; refused=0
    fi
    printf '%s\t%s\t%s of %s\t%s\t%s (refused %s)\t%s\n' "$name" "$what" "$failed" "$ran" "$files" "$apart" "$refused" "$cells" | tee -a "$work/mutation.tsv"
done
git checkout -q -- crates/eval-core/src
cargo build -p daemon --example eval_runner --features eval-runner --locked > "$work/restore.build.log" 2>&1
echo MUTATION-DONE
