#!/bin/bash
# byhand-operator.sh BIN
# The operator's commands under a launch for an organization, by hand on one data root and one daemon (debug profile,
# development payload): three writers of the workspace `ws-1` and the note `first` (two organizations and a launch
# that names none), `workspace show` as each, `workspace delete-memory` as one organization, the reference client as
# each behind it, and a search of every file under the data root for the organizations' names.
set -u
bin="$1"
S=/data/tsw/tmp/h443.hxwF8f
W="$S/bh/operator"
rm -rf "$W"
mkdir -p "$W/payload/bin" "$W/home" "$W/config"
mkdir -m 700 "$W/data"
printf '#dev-binary-bytes' > "$W/payload/bin/tool"
chmod 700 "$W/payload/bin/tool"
printf 'dev notices' > "$W/payload/notices.txt"
base=(env -i "XDG_DATA_HOME=$W/data" "XDG_CONFIG_HOME=$W/config" "HOME=$W/home" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1)
as() {
  local org="$1"
  shift
  if [ "$org" = "-" ]; then
    "${base[@]}" "$@"
  else
    "${base[@]}" "EIDNARA_ORGANIZATION=$org" "$@"
  fi
}
statement() {
  printf '{"workspace":"ws-1","existing_project":false,"write":{"put":{"name":"first","memory":{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$1"
}
A=zebrine-org
B=quagga-org
echo "## build: $(sha256sum "$bin" | cut -c1-16)"
echo "## host start"
"${base[@]}" "$bin" start --payload-dir "$W/payload" | cut -c1-90
touch "$W/data/eidnara/portable-seeding.marker"
for try in $(seq 1 60); do
  out=$(as "$A" "$bin" gateway --seed "$(statement 'the harbor opens at six')" 2>&1)
  case "$out" in *store_starting*) sleep 1 ;; *) break ;; esac
done
echo "## $A seeds first: $out"
echo "## $B seeds first: $(as "$B" "$bin" gateway --seed "$(statement 'the harbor opens at nine')" 2>&1)"
echo "## a launch that names none seeds first: $(as - "$bin" gateway --seed "$(statement 'the harbor opens at noon')" 2>&1)"
for who in "$A" "$B" -; do
  echo "## workspace show --workspace ws-1, launched for: $who"
  as "$who" "$bin" workspace show --workspace ws-1 2>&1
  echo "exit=$?"
done
echo "## workspace delete-memory --workspace ws-1 --operator op-1, launched for: $B"
for try in $(seq 1 20); do
  out=$(as "$B" "$bin" workspace delete-memory --workspace ws-1 --operator op-1 2>&1)
  status=$?
  if [ $status -eq 0 ]; then break; fi
  sleep 0.5
done
echo "$out"
echo "exit=$status tries=$try"
for who in "$A" "$B" -; do
  echo "## workspace show --workspace ws-1 behind the delete, launched for: $who"
  as "$who" "$bin" workspace show --workspace ws-1 2>&1
  echo "exit=$?"
  echo "## the reference client behind the delete, launched for: $who"
  as "$who" "$S/bin/reference_client" ws-1 harbor "$bin" gateway 2>&1 | grep -E '"results"|"content"|reference_client:'
done
echo "## files under the data root that hold an organization's name (grep -rlaF), with the daemon running"
for name in "$A" "$B"; do
  echo "$name: $(grep -rlaF -- "$name" "$W/data" 2>/dev/null | wc -l) files"
done
echo "## host stop"
"${base[@]}" "$bin" stop | cut -c1-90
echo "## the same search with the daemon stopped, the write-ahead logs settled"
for name in "$A" "$B"; do
  echo "$name: $(grep -rlaF -- "$name" "$W/data" 2>/dev/null | wc -l) files"
done
echo "## and a text that is stored, for the search's own control"
echo "the harbor opens at six: $(grep -rlaF -- 'the harbor opens at six' "$W/data" 2>/dev/null | wc -l) files"
rm -rf "$W/data" "$W/payload"
