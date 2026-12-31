#!/bin/bash
# usage: walk.sh <variant or "base"> -> runs/walk-<variant>.tsv, and one line: the variant, the walk's exit status, its verdicts
# Outside seat h444: the retention walk over the second provider under one variant.
export PATH=/opt/node/line-24/bin:$PATH
here=/data/tsw/checkout/research/outside-h444
S=$(cat /home/tsw/research/outside/scratch-path.txt)
m=$1; mut=$m; [ "$m" = base ] && mut=
B=$(mktemp -d -p "$S" walk.XXXXXX)
bun $here/provider.ts open "$B/store"
SECOND_MUT=$mut bun $here/retention-walk.ts "$B/store" bun $here/provider.ts gateway "$B/store" > $here/runs/walk-$m.tsv 2> $here/runs/walk-$m.err
status=$?
cp "$B/store/records.json" $here/runs/walk-$m.store.json
rm -rf "$B"
printf '%s\texit %s\t%s\t%s\n' "$m" "$status" "$(grep -c 'kept against the documents' $here/runs/walk-$m.tsv) kept against the documents" "$(tail -n +2 $here/runs/walk-$m.tsv | awk -F'\t' '$6=="kept against the documents"{printf "%s ", $1} /^answer/{printf "[%s] ", $2}')"
