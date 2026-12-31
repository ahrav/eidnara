#!/bin/bash
# seed.sh: the same two statements, byte for byte but for one made-up word, into each of the three roots.
# Names equal on purpose: workspace ws-1, memory name first, the project directory, the author me.
. ~/research/outside/h480/rig.sh
stmt_unmapped() { printf '{"workspace":"ws-1","existing_project":false,"write":{"put":{"name":"first","memory":{"category":"FACT","summary":"the harbor opens at six for %s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$1"; }
stmt_mapped() { printf '{"workspace":"ws-1","directory":"%s","existing_project":true,"write":{"put":{"name":"first","memory":{"category":"FACT","summary":"the tide table of %s hangs by the door","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$S/proj/harbor" "$1"; }
seed() {
  local who="$1" word="$2"
  as "$who" touch "$(as "$who" sh -c 'echo ${XDG_DATA_HOME:-$HOME/.local/share}')/eidnara/portable-seeding.marker"
  for s in "$(stmt_unmapped "$word")" "$(stmt_mapped "$word")"; do
    for try in $(seq 1 60); do
      out=$(as "$who" "$HOSTBIN" gateway --seed "$s" 2>&1); st=$?
      case "$out" in *store_starting*) sleep 1 ;; *) break ;; esac
    done
    echo "### [$who] eidnara-host gateway --seed '$s'"
    echo "$out"; echo "--- exit $st (tries $try)"
  done
}
seed acme zorvexa
seed globex quimbly
seed login plorfin
count zorvexa; count quimbly; count plorfin
