#!/bin/bash
# One run with the client's program in a gateway's place: run-place.sh <label> <pinned|rel|tip> <1|2> <mistake|->
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h569.yjgBtS
label=$1; build=$2; cases=$3; mistake=$4; shift 4
case "$build" in
  pinned) dir=$S/pinned/build; digest=$(cat $S/pinned/digest.txt) ;;
  rel) dir=$S/rel/unpacked/package; digest=$(cat $S/rel/unpacked/digest.txt) ;;
  tip) dir=$S/tip/package; digest=$(cat $S/tip/digest.txt) ;;
esac
args=(--cases "$cases" --data "$S/d/$label" --revision "h569-$label" --build "$dir" --digest "$digest" --place "$S/second/client/launcher.sh" --filter "$S/second/client/${CLIENT:-filter-2.ts}")
[ "$mistake" != - ] && args+=(--mistake "$mistake")
start=$(date +%s)
timeout 900 "$S/second/target/release/second" "${args[@]}" "$@" > "$S/out/$label.json" 2> "$S/out/$label.err"
status=$?
[ $status -ne 0 ] && XDG_DATA_HOME="$S/d/$label" "$dir/payload/bin/eidnara-host" stop >> "$S/out/$label.err" 2>&1 < /dev/null
end=$(date +%s)
echo "$label place build=$build cases=$cases mistake=$mistake exit=$status seconds=$((end-start))" > "$S/out/$label.sum"
jq -c '{passed, bound_versions, cases: (.cases|length), pass: ([.cases[]|select(.result=="pass")]|length), fail: ([.cases[]|select(.result=="fail")]|length), not_served: (.not_served|length), listed: (.listed_but_not_served|length), answered_in_place, program: (.program // "null")[0:12], build: .build[0:12]}' "$S/out/$label.json" >> "$S/out/$label.sum" 2>&1
rm -rf "${S:?}/d/${label:?}"
