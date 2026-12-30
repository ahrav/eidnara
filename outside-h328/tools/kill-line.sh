#!/bin/sh
# kill-line.sh <case directory>: a daemon ended inside a rebuild and started again: when it ended, what a search and
# the status said at each look behind the start, and how the probes differ from the one before the rebuild.
dir=$1
echo "== $(basename $dir)"
grep -E 'requested|answered|ends' $dir/killed.events.tsv | cut -c1-200 | sed 's/^/  /'
jq -r 'to_entries | map(select(.key != "seed")) | sort_by(.key | split(" ")[0] | tonumber)[] | if (.value|type)=="string" then "  \(.key)\t\(.value)" elif (.key|test("status")) then "  \(.key)\trecord \(.value.record.state)/\(.value.record.attempt_id // "-") admission \(.value.admission.state) blocked \(.value.progress.blocked // "null") lag \(.value.progress.lag_commits // "null")" else empty end' $dir/check.json | cut -c1-420
jq -s '.[0] * .[1]' $dir/killed.json $dir/check.json > $dir/both.json
for p in reopened settled committed; do $(dirname $0)/compare.sh $dir/both.json before $p | head -8 | cut -c1-240 | sed 's/^/  /'; done
grep 'daemon: search' $dir/check.stderr | cut -c22-250 | sed 's/^/  log /'
