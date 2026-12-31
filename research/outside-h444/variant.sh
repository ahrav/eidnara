#!/bin/bash
# usage: variant.sh <variant or "base"> -> one line: counts over version 2's directory and the case files that fail
# Outside seat h444, after outside seat h269's script of the same name. The run's report stays as runs/var-<variant>.json.
# SECOND_DIR names another case directory, as a copy of the default branch's 83 files.
export PATH=/opt/node/line-24/bin:$PATH
here=/data/tsw/checkout/research/outside-h444
S=$(cat /home/tsw/research/outside/scratch-path.txt)
m=$1; mut=$m; [ "$m" = base ] && mut=
tag="var-$m"
B=$(mktemp -d -p "$S" var.XXXXXX)
dir=${SECOND_DIR:-/data/tsw/checkout/crates/portable-conformance/fixtures-version-2}
SECOND_MUT=$mut /data/tsw/checkout/target/debug/second-provider second $here/provider.ts "$dir" "outside-h444 variant $m" "$B" > $here/runs/$tag.json 2> $here/runs/$tag.err
rm -rf "$B"
counts=$(jq -r '"\([.cases[]|select(.result=="pass")]|length) pass, \([.cases[]|select(.result=="fail")]|length) fail, \([.cases[]|select(.result=="not_served")]|length) not served"' $here/runs/$tag.json)
fails=$(jq -r '.cases[]|select(.result=="fail")|.name' $here/runs/$tag.json | while IFS= read -r n; do awk -F'\t' -v n="$n" '$1==n{print $2}' $here/names-v2.tsv; done | tr '\n' ' ')
printf '%s\t%s\t%s\n' "$m" "$counts" "$fails"
