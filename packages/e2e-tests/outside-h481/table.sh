#!/bin/sh
# One line an arm of each run whose log stands in the directory $1, as `reader-compare.ts` printed it: the run's
# name, the harness, the workflow, the extractor's captures, the reader that was lived, the age and the means, the
# three shares of `eval_runner compare-score`, what the model inputs showed of the replaced values, and what each of
# the four readers answers from those inputs. Usage: sh outside-h481/table.sh <directory of logs> > table.tsv
printf 'run\tharness\tworkflow\tcaptures\treader\tage\tmeans\tcorrect\tmissed\tstale\tinput_shows_replaced\tboth\tsentence\tstale_current\tstale_replaced\tstale_first\tstale_last\tcorrect_current\tcorrect_replaced\tcorrect_first\tcorrect_last\ttasks\tlived_as_predicted\n'
for log in "$1"/*.log; do
    run=$(basename "$log" .log)
    grep -E '^(opencode|pi) ' "$log" | awk -F '\t' -v run="$run" '{
        split($1, head, " "); sub("captures=", "", head[3]); sub("reader=", "", head[4]);
        sub("correct ", "", $4); sub("missed ", "", $5); sub("stale ", "", $6);
        sub("input shows replaced ", "", $7); sub("both ", "", $8); sub("sentence ", "", $9);
        gsub(/stale by reader |current |replaced |first |last |,/, "", $10); split($10, stale, " ");
        gsub(/correct by reader |current |replaced |first |last |,| of/, "", $11); split($11, right, " ");
        sub("lived as predicted ", "", $12);
        printf "%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n", run, head[1], head[2], head[3], head[4], $2, $3, $4, $5, $6, $7, $8, $9, stale[1], stale[2], stale[3], stale[4], right[1], right[2], right[3], right[4], right[5], $12
    }'
done
