#!/bin/bash
# kinds.sh: a revise and a merge of records whose source kind is not `assistant`, delivered again with nothing moved.
#
#   BUILD=tip kinds.sh <data root> <label> <plugin source dir>
#
# The records are a host's: lineage `eidnara_memory`, put by the gateway's seeding mode with the source kind
# assistant, model, user or memory_classifier, in a project of their own. The call under test is the memory tool's
# (OpenCode, session ses-k): a revise that states new words, and a merge of two records of one kind. It is sent once,
# and again with the same tool-call id in a new process. One line a cell: the two answers' classes, and the rows of
# `decisions` that hold the call's word, all|live.
source "$HOME/research/outside/rig/env.sh"
root=$1; label=$2; src=$3
tag=$(echo "$label" | tr -cd 'a-z0-9')
log=$OUT/kinds-$label.log
: > "$log"
put() { host "$root" gateway --seed "{\"workspace\":\"ws-k\",\"directory\":\"$1\",\"existing_project\":true,\"write\":{\"put\":{\"name\":\"$2\",\"memory\":{\"category\":\"CONSTRAINTS\",\"summary\":\"$3\",\"rationale\":\"\",\"source_kind\":\"$4\",\"lineage\":\"eidnara_memory\"}}}}" 2>&1 | grep -o 'mem_[0-9a-f]*' | head -1; }
call() { run "$root" env H411_PLUGIN_SRC="$src" bun "$RIG/tool.ts" "$root/eidnara/run/connection.json" opencode - "$1" 2>&1 | tail -1; }
class() { case "$1" in *'outcome\":\"already applied'*) echo "already applied" ;; *'outcome\":\"applied'*) echo "applied" ;; *'could not be matched'*) echo "refused: could not be matched" ;; *) echo "other" ;; esac; }
P=$S/proj/kinds-$tag; mkdir -p "$P"
for kind in assistant model user memory_classifier; do
  for action in revise merge; do
    W=kw${tag}${kind}${action}x
    a=$(put "$P" "a-$kind-$action" "kb$tag$kind$action the gate opens at five" "$kind")
    b=$(put "$P" "b-$kind-$action" "kb$tag$kind$action the gate closes at nine" "$kind")
    if [ "$action" = revise ]; then args="{\"objectId\":\"$a\",\"content\":\"$W the gate opens at six\"}"
    else args="{\"objectIds\":[\"$a\",\"$b\"],\"category\":\"CONSTRAINTS\",\"content\":\"$W the gate opens at six and closes at nine\"}"; fi
    st="[{\"project\":\"$P\",\"session\":\"ses-k\",\"kind\":\"memory\",\"toolCallId\":\"c-$kind-$action\",\"action\":\"$action\",\"args\":$args}]"
    first=$(call "$st"); again=$(call "$st"); r=$(rows_with "$root" "$W")
    printf '%s\t%s/%s\tfirst: %s\tagain: %s\trows %s\n' "$label" "$action" "$kind" "$(class "$first")" "$(class "$again")" "$r"
    { echo "## $action of records of source kind $kind (project $P)"; echo "call: $st"; echo "first: $first"; echo "again: $again"; echo "rows: $r"; echo; } >> "$log"
  done
done
