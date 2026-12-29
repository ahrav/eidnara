#!/bin/bash
# usage: variant.sh <mutation list or "base">  -> one line: counts and the failing case files, over both directories
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/tmp/h269.1DqF2P/second
m=$1; mut=$m; [ "$m" = base ] && mut=
out="$m:"
for dir in fixtures fixtures-version-2; do
  tag="var-$m-$dir"
  B=$(mktemp -d -p /data/tsw/tmp/h269.1DqF2P var.XXXXXX)
  SECOND_WORDS=1 SECOND_MUT=$mut ./adapter/target/debug/second-provider second $PWD/provider.ts ../tip/crates/portable-conformance/$dir "second-provider-h269 variant $m" $B > runs/$tag.json 2> runs/$tag.err
  rm -rf "$B"
  counts=$(jq -r '"\([.cases[]|select(.result=="pass")]|length)p/\([.cases[]|select(.result=="fail")]|length)f/\([.cases[]|select(.result=="not_served")]|length)n"' runs/$tag.json)
  fails=$(jq -r '.cases[]|select(.result=="fail")|.name' runs/$tag.json | while IFS= read -r n; do awk -F'\t' -v n="$n" '$1==n{print $2}' names.tsv | sed 's|.*/||'; done | tr '\n' ' ')
  out="$out [$dir $counts] $fails"
done
echo "$out"
