#!/bin/sh
# The distinct statements of one census directory, with each run's data roots made one.
# Usage: distinct.sh <census dir> <temporary directory's real path> > distinct.jsonl
# A statement's file and text hold the data root of its daemon, which stands in the temporary directory under a
# name of the run's own; the root's name and a real build's `data` below it are cut, so that two runs compare.
tmp=$(printf '%s' "$2" | sed 's/[.[\*^$/]/\\&/g')
cat "$1"/*.jsonl | grep -v '"process"' | jq -c --arg root "^$tmp/[^/]+/(data/)?" --arg any "$tmp/[^/' ]+(/data)?" \
  '{db: (.db | sub($root; "")), readonly, trigger: (.trigger | gsub($any; "<ROOT>")), sql: (.sql | gsub($any; "<ROOT>"))}' | sort -u
