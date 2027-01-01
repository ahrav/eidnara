#!/bin/bash
# One run: run.sh <label> <pinned|rel|tip> <1|2|dir> <none|program> [mistake] [extra args...]
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h569.yjgBtS
label=$1; build=$2; cases=$3; through=$4; mistake=$5; shift 5
args=(--cases "$cases" --data "$S/d/$label" --revision "h569-$label")
case "$build" in
  pinned) args+=(--build pinned) ;;
  rel) args+=(--build "$S/rel/unpacked/package" --digest "$(cat $S/rel/unpacked/digest.txt)") ;;
  tip) args+=(--build "$S/tip/package" --digest "$(cat $S/tip/digest.txt)") ;;
esac
[ "$through" = program ] && args+=(--program "bun run $S/second/client/${CLIENT:-filter-1.ts}")
[ -n "$mistake" ] && [ "$mistake" != - ] && args+=(--mistake "$mistake")
start=$(date +%s)
"$S/second/target/release/second" "${args[@]}" "$@" > "$S/out/$label.json" 2> "$S/out/$label.err"
status=$?
end=$(date +%s)
echo "$label build=$build cases=$cases through=$through mistake=${mistake:--} exit=$status seconds=$((end-start))" > "$S/out/$label.sum"
jq -c '{passed, bound_versions, cases: (.cases|length), pass: ([.cases[]|select(.result=="pass")]|length), fail: ([.cases[]|select(.result=="fail")]|length), not_served: (.not_served|length), listed: (.listed_but_not_served|length), answered_in_place, passed_over: (.passed_over|length)}' "$S/out/$label.json" >> "$S/out/$label.sum" 2>&1
rm -rf "${S:?}/d/${label:?}"
