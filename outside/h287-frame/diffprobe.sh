#!/bin/bash
# diffprobe.sh <snapshot> <out dir> [start arguments]...: B's questions asked of a copy of the snapshot under several
# bindings and scan bounds, for a comparison of two builds answer by answer (EHOST names the build's launcher, the
# start arguments its payload): sixty queries (the fifty and ten that many records hold), each Find with its Reads,
# as pat, quinn and sam under version 2, as pat under version 1, each with the default bound and with --scan-bound
# 16 and 5, so that a Find is cut and the caller's next Find goes on behind the cut.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
name="$1"; out="$2"; shift 2; q="x-$name-$(basename "$out")"; dir="$SCR/w/zeta/app"
rm -rf "$SCR/$q" "$out"; mkdir -p "$out"; cp -a "$SCR/snap/$name/root" "$SCR/$q"
host "$q" start "$@" < /dev/null > "$out/start.json" 2>&1; sleep 8
jq '. + ["Interleave", "Interleave shared", "Interleave own", "crane container batch", "container batch Tuesday", "pat keeps crane log", "quinn audits crane", "crane log 9 container batch 77", "Friday", "harbor crane lifts"]' "$SCR/fx/queries50.json" > "$out/queries60.json"
bind() { jq -cn --arg p "$1" --argjson v "$2" --arg d "$dir" '{versions:$v,workspace:"zeta",principal:$p,host_session:"diff",sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}'; }
for who in "pat [1,2]" "quinn [1,2]" "sam [1,2]" "pat [1]"; do
  set -- $who
  for bound in default 16 5; do
    opts=""; [ "$bound" = default ] || opts="--scan-bound $bound"
    H287_PASSES=1 HOME="${H287_HOME:-$SCR/home}" XDG_CONFIG_HOME="${H287_HOME:-$SCR/home}/.config" XDG_DATA_HOME="$SCR/$q" bun "$TOOLS/ask.ts" "$EHOST" "$(bind "$1" "$2")" "$out/queries60.json" "$out/$1-v$(tr -d '[],' <<< "$2")-$bound.times.tsv" $opts > "$out/$1-v$(tr -d '[],' <<< "$2")-$bound.jsonl" 2>>"$out/ask.err"
  done
done
host "$q" stop > /dev/null 2>&1; rm -rf "$SCR/$q"
wc -l "$out"/*.jsonl | tail -1
