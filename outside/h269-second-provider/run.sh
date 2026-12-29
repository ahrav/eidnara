#!/bin/bash
# usage: run.sh <tag> <fixtures dir name> [env assignments...]  -> runs/<tag>.json
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/tmp/h269.1DqF2P/second
tag=$1; dir=$2; shift 2
B=$(mktemp -d -p /data/tsw/tmp/h269.1DqF2P run.XXXX)
env "$@" ./adapter/target/debug/second-provider second $PWD/provider.ts ../tip/crates/portable-conformance/$dir "second-provider-h269 $tag" $B > runs/$tag.json 2> runs/$tag.err
jq -r '"contract_version=\(.contract_version) build=\(.build) host_revision=\(.host_revision) passed=\(.passed)", "pass=\([.cases[]|select(.result=="pass")]|length) fail=\([.cases[]|select(.result=="fail")]|length) not_served=\([.cases[]|select(.result=="not_served")]|length) listed_but_not_served=\(.listed_but_not_served|length)", (.cases[] | select(.result=="fail") | "FAIL | \(.name[0:100]) | step \(.step) | \(.reason)"[0:700])' runs/$tag.json
rm -rf "$B"
