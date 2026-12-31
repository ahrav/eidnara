#!/bin/bash
# seeddrift.sh: the table of drift.ts on the third road that writes at the default branch's tip: the gateway's
# seeding mode (`eidnara-host gateway --seed`, test support), a statement sent again after something moved.
#
#   BUILD=tip seeddrift.sh <data root> <plugin source dir> <label>
#
# Each cell is a project of its own, which the statement maps. first: the statement under test, once. move: what
# changes. retry: the same statement again. One line a cell: the first and the retry as printed, and the rows of
# `decisions` whose text holds the cell's made-up word, all|live, behind each.
source "$HOME/research/outside/rig/env.sh"
root=$1; src=$2; label=$3
tag=$(echo "$label" | tr -cd 'a-z0-9')
log=$OUT/seeddrift-$label.log
: > "$log"
mem() { printf '{"category":"CONSTRAINTS","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}' "$1"; }
stmt() { printf '{"workspace":"ws-seed","directory":"%s","existing_project":true,"write":%s}' "$1" "$2"; }
send() { host "$root" gateway --seed "$1" 2>&1 | tr '\n' ' '; }
pi() { H411_PLUGIN_SRC=$src run "$root" env H411_PLUGIN_SRC="$src" bun "$RIG/tool.ts" "$root/eidnara/run/connection.json" pi - "$1" 2>&1 | tail -1 | cut -c1-160; }
n=0
for form in put correct retire; do
  for move in none seed-correct pi-revise pi-archive user-reject; do
    if [ "$form" = retire ] && [ "$move" != none ]; then continue; fi
    n=$((n+1)); W=ws${tag}${n}x; B=bs${tag}${n}x; M=ms${tag}${n}x
    P=$S/proj/$tag/$n; mkdir -p "$P"
    base=$(send "$(stmt "$P" "{\"put\":{\"name\":\"base-$n\",\"memory\":$(mem "$B the gate opens at five")}}")")
    bid=$(echo "$base" | grep -o 'mem_[0-9a-f]*' | head -1)
    case $form in
      put) st=$(stmt "$P" "{\"put\":{\"name\":\"w-$n\",\"memory\":$(mem "$W the gate opens at six")}}"); word=$W ;;
      correct) st=$(stmt "$P" "{\"correct\":{\"predecessor\":{\"object_id\":\"$bid\",\"revision\":1},\"memory\":$(mem "$W the gate opens at six")}}"); word=$W ;;
      retire) st=$(stmt "$P" "{\"retire\":{\"memory\":{\"object_id\":\"$bid\",\"revision\":1}}}"); word=$B ;;
    esac
    first=$(send "$st"); r1=$(rows_with "$root" "$word")
    wid=$(echo "$first" | grep -o 'mem_[0-9a-f]*' | head -1); wrev=$(echo "$first" | grep -o '"revision":[0-9]*' | grep -o '[0-9]*$')
    moved=""
    case $move in
      seed-correct) moved=$(send "$(stmt "$P" "{\"correct\":{\"predecessor\":{\"object_id\":\"$wid\",\"revision\":$wrev},\"memory\":$(mem "$M the gate opens at seven")}}")") ;;
      pi-revise) moved=$(pi "[{\"project\":\"$P\",\"session\":\"ses-b\",\"kind\":\"memory\",\"toolCallId\":\"m1\",\"action\":\"revise\",\"args\":{\"objectId\":\"$wid\",\"content\":\"$M the gate opens at seven\"}}]") ;;
      pi-archive) moved=$(pi "[{\"project\":\"$P\",\"session\":\"ses-b\",\"kind\":\"memory\",\"toolCallId\":\"m1\",\"action\":\"archive\",\"args\":{\"objectId\":\"$wid\",\"reason\":\"no longer true\"}}]") ;;
      user-reject) moved=$(pi "[{\"project\":\"$P\",\"session\":\"ses-u\",\"kind\":\"mark\",\"line\":\"explicit_reject $wid\"}]") ;;
    esac
    retry=$(send "$st"); r2=$(rows_with "$root" "$word")
    same=no; [ "$first" = "$retry" ] && same=yes
    printf '%s/%s\tfirst: %s\t[%s]\tretry prints the same: %s\t[%s]\n' "$form" "$move" "$first" "$r1" "$same" "$r2"
    { echo "## $form/$move (project $P)"; echo "statement: $st"; echo "first [$r1]: $first"; echo "moved: $moved"; echo "retry [$r2]: $retry"; echo; } >> "$log"
  done
done
