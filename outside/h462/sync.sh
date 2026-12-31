#!/usr/bin/env bash
# Outside seat h462: copies the scripts, the records and the requests of the seat into the branch's tree.
set -eu
S=/data/tsw/tmp/h462.zUcEEk
H=/home/tsw/research/outside/h462
D=$S/tip/outside/h462
mkdir -p "$D/requests"
cp "$H"/m-run.sh "$H"/m-sum.sh "$H"/s-run.sh "$H"/table.sh "$S"/notice.ts "$S"/shape.sh "$S"/sync.sh "$D"/
rsync -a --delete --exclude "*.files" --exclude "*.sha" --exclude "*-run2" --max-size=250k "$H"/m "$H"/s "$H"/r "$H"/proto "$H"/pi "$D"/
find "$D" -name '*.host-log.txt' ! -path '*large-19500-b*' ! -path '*dcp-path-b*' ! -path '*dcp-more*' -delete
cp /home/tsw/requests/OUTSIDE-use-*.md "$D/requests/"
