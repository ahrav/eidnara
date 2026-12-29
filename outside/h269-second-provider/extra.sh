#!/bin/bash
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/tmp/h269.1DqF2P/second
m=${1:-}; tag="extra-${m:-base}"
B=$(mktemp -d -p /data/tsw/tmp/h269.1DqF2P ex.XXXXXX)
SECOND_EXTRA=1 SECOND_WORDS=1 SECOND_MUT=$m ./adapter/target/debug/second-provider second $PWD/provider.ts ../tip/crates/portable-conformance/fixtures "second-provider-h269 with cautioned and derived" $B > runs/$tag.json 2> runs/$tag.err
rm -rf "$B"
jq -r '"pass=\([.cases[]|select(.result=="pass")]|length) fail=\([.cases[]|select(.result=="fail")]|length) not_served=\([.cases[]|select(.result=="not_served")]|length)", (.cases[] | select(.result=="fail") | "FAIL | \(.name[0:100]) | step \(.step) | \(.reason)"[0:600])' runs/$tag.json
