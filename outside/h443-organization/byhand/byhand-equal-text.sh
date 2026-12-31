#!/bin/bash
# byhand-equal-text.sh BIN
# Two organizations of one data root and one daemon (debug profile, development payload) write one text under one
# workspace id and one note name. The second deletes its workspace's memory; what its delete answers, and what the
# first is answered behind it. A control beside it: the same with two texts.
set -u
bin="$1"
S=/data/tsw/tmp/h443.hxwF8f
run() { # run LABEL TEXT_A TEXT_B
  local label="$1"; local ta="$2"; local tb="$3"
  local W="$S/bh/equal-$label"
  rm -rf "$W"
  mkdir -p "$W/payload/bin" "$W/home" "$W/config"
  mkdir -m 700 "$W/data"
  printf '#dev-binary-bytes' > "$W/payload/bin/tool"
  chmod 700 "$W/payload/bin/tool"
  printf 'dev notices' > "$W/payload/notices.txt"
  local base=(env -i "XDG_DATA_HOME=$W/data" "XDG_CONFIG_HOME=$W/config" "HOME=$W/home" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1)
  statement() {
    printf '{"workspace":"ws-1","existing_project":false,"write":{"put":{"name":"first","memory":{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$1"
  }
  echo "## case $label: A writes \"$ta\", B writes \"$tb\""
  "${base[@]}" "$bin" start --payload-dir "$W/payload" > /dev/null
  touch "$W/data/eidnara/portable-seeding.marker"
  local try out
  for try in $(seq 1 60); do
    out=$("${base[@]}" EIDNARA_ORGANIZATION=zebrine-org "$bin" gateway --seed "$(statement "$ta")" 2>&1)
    case "$out" in *store_starting*) sleep 1 ;; *) break ;; esac
  done
  echo "A: $out"
  echo "B: $("${base[@]}" EIDNARA_ORGANIZATION=quagga-org "$bin" gateway --seed "$(statement "$tb")" 2>&1)"
  # Each reads its note once, so that a real build publishes what it publishes of a served memory.
  "${base[@]}" EIDNARA_ORGANIZATION=zebrine-org "$S/bin/reference_client" ws-1 harbor "$bin" gateway > /dev/null 2>&1
  "${base[@]}" EIDNARA_ORGANIZATION=quagga-org "$S/bin/reference_client" ws-1 harbor "$bin" gateway > /dev/null 2>&1
  sleep 2
  local status
  for try in $(seq 1 30); do
    out=$("${base[@]}" EIDNARA_ORGANIZATION=quagga-org "$bin" workspace delete-memory --workspace ws-1 --operator op-1 2>&1)
    status=$?
    if [ "$try" = 1 ]; then echo "B's delete, first answer (exit $status): $(printf '%s' "$out" | head -n 1 | cut -c1-200)"; fi
    if [ $status -eq 0 ]; then break; fi
    sleep 0.5
  done
  echo "B's delete, last answer (exit $status, try $try): $(printf '%s' "$out" | head -n 1 | cut -c1-200)"
  echo "A's show: $("${base[@]}" EIDNARA_ORGANIZATION=zebrine-org "$bin" workspace show --workspace ws-1 2>/dev/null)"
  echo "A's client: $("${base[@]}" EIDNARA_ORGANIZATION=zebrine-org "$S/bin/reference_client" ws-1 harbor "$bin" gateway 2>&1 | grep -E '"content"|reference_client:' | cut -c1-200)"
  echo "B's show: $("${base[@]}" EIDNARA_ORGANIZATION=quagga-org "$bin" workspace show --workspace ws-1 2>/dev/null)"
  echo "B's client: $("${base[@]}" EIDNARA_ORGANIZATION=quagga-org "$S/bin/reference_client" ws-1 harbor "$bin" gateway 2>&1 | grep -E '"results"|reference_client:' | cut -c1-200)"
  "${base[@]}" "$bin" stop > /dev/null
  rm -rf "$W"
}
echo "## build: $(sha256sum "$bin" | cut -c1-16)"
run same "the harbor opens at six" "the harbor opens at six"
run other "the harbor opens at six" "the harbor opens at nine"
