#!/bin/bash
# usage: run.sh <tag> <case directory> [env assignments...]  -> runs/<tag>.json and a summary on standard output
# Outside seat h444, after outside seat h269's script of the same name.
export PATH=/opt/node/line-24/bin:$PATH
here=/data/tsw/checkout/research/outside-h444
S=$(cat /home/tsw/research/outside/scratch-path.txt)
tag=$1; dir=$2; shift 2
B=$(mktemp -d -p "$S" run.XXXXXX)
env "$@" /data/tsw/checkout/target/debug/second-provider second $here/provider.ts "$dir" "outside-h444 $tag" "$B" > $here/runs/$tag.json 2> $here/runs/$tag.err
jq -r '"contract_version=\(.contract_version) build=\(.build[0:60]) host_revision=\(.host_revision) passed=\(.passed)", "pass=\([.cases[]|select(.result=="pass")]|length) fail=\([.cases[]|select(.result=="fail")]|length) not_served=\([.cases[]|select(.result=="not_served")]|length)", (.cases[] | select(.result=="fail") | "FAIL | \(.name[0:90]) | step \(.step) | \(.reason)"[0:600])' $here/runs/$tag.json
rm -rf "$B"
