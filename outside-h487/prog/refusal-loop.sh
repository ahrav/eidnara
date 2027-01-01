#!/bin/bash
# Seat h487: what a person does who has no list of a harness's tools. The trial is started with every list of
# `permissions.tools` empty; behind each refusal the list that it printed is put into the file of inputs and the
# trial is started again with a new --out, until it ends with a report or the refusal is of another kind.
# usage: refusal-loop.sh <harness file> <harness name> <directory with workflow.json labels.json inputs.json truth.json> <out prefix>
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h487.LmQW
file=$1; name=$2; dir=$3; prefix=$4
cd /data/tsw/checkout/packages/e2e-tests || exit 1
jq -c --arg n "$name" '.permissions.tools = {($n): {none: [], keyed: [], eidnara: [], eidnara_off: []}}' "$dir/inputs.json" > "$dir/inputs-$name.json"
for n in 1 2 3 4 5 6 7 8 9; do
  began=$(date +%s)
  XDG_CACHE_HOME=$S/cache NO_PROXY=127.0.0.1,localhost no_proxy=127.0.0.1,localhost H487_TRUTH=$dir/truth.json \
    timeout 3000 bun $S/prog/run-compare.ts /data/tsw/checkout --harnesses "$file" --workflow "$dir/workflow.json" \
    --inputs "$dir/inputs-$name.json" --labels "$dir/labels.json" --out "$prefix$n" > "$prefix$n.log" 2>&1
  status=$?
  last=$(grep -v '^\s*$' "$prefix$n.log" | tail -1)
  echo "start $n: exit $status after $(( $(date +%s) - began )) s: $last"
  [ $status -eq 0 ] && break
  means=$(echo "$last" | sed -n "s/^eval:compare: the arm $name-[a-z]*-\([a-z_]*\): Error: turn [0-9:]* offered \(.*\) and the inputs state.*$/\1/p")
  offered=$(echo "$last" | sed -n "s/^eval:compare: the arm $name-[a-z]*-\([a-z_]*\): Error: turn [0-9:]* offered \(.*\) and the inputs state.*$/\2/p")
  [ -z "$means" ] && break
  jq -c --arg n "$name" --arg m "$means" --arg o "$offered" '.permissions.tools[$n][$m] = ($o | split(","))' "$dir/inputs-$name.json" > "$dir/inputs-$name.next" && mv "$dir/inputs-$name.next" "$dir/inputs-$name.json"
  rm -rf "$prefix$n/arms"
done
