#!/bin/bash
# walk10.sh: the stated data root (--data-root) on the prototype build: the first organization's lines, which state
# its own root, sent with the second organization's root in the variable, with the variable left out, and as written.
. ~/research/outside/h480/rig.sh
D=$S/proj/harbor
stmt() { printf '{"workspace":"ws-1","existing_project":false,"write":{"put":{"name":"%s","memory":{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$1" "$2"; }
echo "@@ build: $(as acme "$HOSTBIN" --version | tr '\n' ' ')"
echo "@@ a memory of its own in each organization under an equal name, so an equal key"
out=$(as acme "$HOSTBIN" gateway --seed "$(stmt fourth 'the buoy of zorvexa is painted red')"); echo "acme: $out"
out2=$(as globex "$HOSTBIN" gateway --seed "$(stmt fourth 'the buoy of quimbly is painted green')"); echo "globex: $out2"
K=$(echo "$out" | jq -r .object_id)
ROOT="$S/acme/data"
shows() { echo "@@ $1: acme $(as acme "$HOSTBIN" workspace show --workspace ws-1 2>/dev/null); globex $(as globex "$HOSTBIN" workspace show --workspace ws-1 2>/dev/null); login $(as login "$HOSTBIN" workspace show --workspace ws-1 2>/dev/null)"; }
shows "before"
for who in acme-as-globex login; do
  echo "@@ the first organization's lines, each stating --data-root $ROOT, run as: $who"
  run "$who" "$HOSTBIN" workspace show --workspace ws-1 --data-root "$ROOT"
  run "$who" "$HOSTBIN" workspace archive --workspace ws-1 --operator op-1 --data-root "$ROOT"
  run "$who" "$HOSTBIN" workspace export --workspace ws-1 --operator op-1 --to "$S/acme/export-guard.jsonl" --data-root "$ROOT"
  run "$who" "$HOSTBIN" workspace restore --workspace ws-1 --operator op-1 --data-root "$ROOT"
  run "$who" "$HOSTBIN" workspace erase-record --workspace ws-1 --key "$K" --operator op-1 --data-root "$ROOT"
  run "$who" "$HOSTBIN" workspace delete-memory --workspace ws-1 --operator op-1 --data-root "$ROOT"
  shows "behind the refused lines as $who"
done
echo "@@ the file of the refused export: $(ls "$S/acme/export-guard.jsonl" 2>&1)"
echo "@@ the same lines as written, with the first organization's own variable"
run acme "$HOSTBIN" workspace show --workspace ws-1 --data-root "$ROOT"
run acme "$HOSTBIN" workspace erase-record --workspace ws-1 --key "$K" --operator op-1 --data-root "$ROOT"
shows "behind the first organization's own erase"
echo "@@ usage: a stated root that is no absolute path"
run acme "$HOSTBIN" workspace show --workspace ws-1 --data-root data
