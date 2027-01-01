#!/usr/bin/env bash
# Walk 4: a shelf of each person's own, laid by the README's seeding road (test support) with `author` and `own`.
set -uo pipefail
S=/data/tsw/tmp/h538.mOo43H
R="$S/rec"
host="$S/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host"
touch "$S/d/eidnara/portable-seeding.marker"
seed() { # tag name author own(true|false|none) source_kind lineage summary rationale
  local tag=$1 name=$2 author=$3 own=$4 kind=$5 lineage=$6 summary=$7 rationale=$8
  local st
  st=$(jq -cn --arg d "$S/proj" --arg n "$name" --arg a "$author" --arg o "$own" --arg k "$kind" --arg l "$lineage" --arg s "$summary" --arg r "$rationale" \
    '{workspace:"ws-1",directory:$d,existing_project:true,write:{put:{name:$n,memory:{category:"PREFERENCE",summary:$s,rationale:$r,source_kind:$k,lineage:$l}}}}
     + (if $a=="" then {} else {author:$a} end) + (if $o=="none" then {} else {own:($o=="true")} end)')
  "$S/e" "$host" gateway --seed "$st" > "$R/d-seed-$tag.out" 2> "$R/d-seed-$tag.err"
  echo "seed $tag (author=${author:-none} own=$own $kind/$lineage): exit $? $(cat "$R/d-seed-$tag.out") $(head -c 300 "$R/d-seed-$tag.err")"
}
seed o1 h538-o1 mirel true assistant eidnara_memory "I want every answer in short sentences." "vexamel o1"
seed o2 h538-o2 mirel true assistant eidnara_memory "The user wants British spelling in prose." "vexamel o2"
seed o3 h538-o3 mirel true user memory_capture "User stated: Run the tests before you show me a diff." "vexamel o3"
seed o4 h538-o4 mirel true user memory_capture "User stated: Do not address me by my first name." "vexamel o4"
seed t1 h538-t1 tomas true assistant eidnara_memory "The user wants American spelling in prose." "vexamel t1"
seed w1 h538-w1 mirel false assistant eidnara_memory "The project uses four-space indentation." "vexamel w1"
seed w2 h538-w2 "" none assistant eidnara_memory "The project's default branch is main." "vexamel w2"
