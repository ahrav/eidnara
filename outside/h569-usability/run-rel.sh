#!/bin/bash
# One run with the crates of the tag eidnara-2026.12.29: run-rel.sh <label> <1|2> <none|program> [--varied all]
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h569.yjgBtS
label=$1; cases=$2; through=$3; shift 3
args=(--cases "$cases" --data "$S/d/$label" --revision "h569-$label" --build "$S/rel/unpacked/package" --digest "$(cat $S/rel/unpacked/digest.txt)")
[ "$through" = program ] && args+=(--program "bun run $S/second/client/filter-2.ts")
start=$(date +%s)
"$S/second-rel/target/release/second-rel" "${args[@]}" "$@" > "$S/out/$label.json" 2> "$S/out/$label.err"
status=$?
end=$(date +%s)
echo "$label crates=eidnara-2026.12.29 build=rel cases=$cases through=$through exit=$status seconds=$((end-start))" > "$S/out/$label.sum"
jq -c '{passed, cases: (.cases|length), pass: ([.cases[]|select(.result=="pass")]|length), fail: ([.cases[]|select(.result=="fail")]|length), not_served: (.not_served|length)}' "$S/out/$label.json" >> "$S/out/$label.sum" 2>&1
rm -rf "${S:?}/d/${label:?}"
