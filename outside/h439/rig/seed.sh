#!/bin/bash
# seed.sh <root> <ws> <dir or -> <kind> <rest>: one seeding statement of the README's form (seat h439).
#   put <name> <category> <summary> [extra members]      correct <object_id> <revision> <category> <summary> [extra]
#   retire <object_id> <revision> [extra]
# One line in out/seed.log: root, workspace, kind, name or id, status, the answer.
S=$(cat ~/research/outside/scratch-path.txt)
root=$1; ws=$2; dir=$3; kind=$4; shift 4
if [ "$dir" = "-" ]; then where='"existing_project":false'; else where="\"directory\":\"$dir\",\"existing_project\":true"; fi
mem() { printf '{"category":"%s","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}' "$1" "$2"; }
case $kind in
  put) tag=$1; w="{\"put\":{\"name\":\"$1\",\"memory\":$(mem "$2" "$3")}}"; extra=$4;;
  correct) tag=$1; w="{\"correct\":{\"predecessor\":{\"object_id\":\"$1\",\"revision\":$2},\"memory\":$(mem "$3" "$4")}}"; extra=$5;;
  retire) tag=$1; w="{\"retire\":{\"memory\":{\"object_id\":\"$1\",\"revision\":$2}}}"; extra=$3;;
esac
st="{\"workspace\":\"$ws\",$where$extra,\"write\":$w}"
[ -f $S/$root/eidnara/portable-seeding.marker ] || touch $S/$root/eidnara/portable-seeding.marker
for try in 1 2 3 4 5 6; do
  out=$($S/rig/host.sh $root gateway --seed "$st" 2>&1); rc=$?
  case "$out" in *store_starting*) sleep 2;; *) break;; esac
done
echo "$root $ws $kind $tag rc=$rc $out" | sed "s|$S|\$S|g" | tee -a ${SEEDLOG:-$S/out/seed.log}
