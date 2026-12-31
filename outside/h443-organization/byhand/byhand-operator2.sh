#!/bin/bash
# byhand-operator2.sh BIN
# Two organizations of one data root and one daemon with equal names (workspace `ws-1`, note `first`), by hand, debug
# profile and development payload: the one archives its workspace and the other is asked; the one erases by the
# other's key and the other is asked; the one exports and the file is searched for the other's text.
set -u
bin="$1"
S=/data/tsw/tmp/h443.hxwF8f
W="$S/bh/operator2"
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
  "${base[@]}" "EIDNARA_ORGANIZATION=$org" "$@"
}
statement() {
  printf '{"workspace":"ws-1","existing_project":false,"write":{"put":{"name":"first","memory":{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$1"
}
client() { # client ORG : the reference client's Find and Read lines, or its word that it found none
  as "$1" "$S/bin/reference_client" ws-1 harbor "$bin" gateway 2>&1 | grep -E '"results"|"content"|"outcome":"missing"|reference_client:' | cut -c1-260
}
A=zebrine-org
B=quagga-org
"${base[@]}" "$bin" start --payload-dir "$W/payload" > /dev/null
touch "$W/data/eidnara/portable-seeding.marker"
for try in $(seq 1 60); do
  outa=$(as "$A" "$bin" gateway --seed "$(statement 'the zebrine harbor opens at six')" 2>&1)
  case "$outa" in *store_starting*) sleep 1 ;; *) break ;; esac
done
outb=$(as "$B" "$bin" gateway --seed "$(statement 'the quagga harbor opens at nine')" 2>&1)
keya=$(printf '%s' "$outa" | jq -r .object_id)
keyb=$(printf '%s' "$outb" | jq -r .object_id)
echo "## $A wrote $outa ; $B wrote $outb"
echo "## 1. $A erases by the key of $B's note: workspace erase-record --workspace ws-1 --key <B's key> --operator op-1"
as "$A" "$bin" workspace erase-record --workspace ws-1 --key "$keyb" --operator op-1 2>&1 | cut -c1-300
echo "exit=${PIPESTATUS[0]}"
echo "## $B's client behind it:"
client "$B"
echo "## 2. $A archives its workspace: workspace archive --workspace ws-1 --operator op-1"
as "$A" "$bin" workspace archive --workspace ws-1 --operator op-1 2>&1 | cut -c1-300
echo "exit=${PIPESTATUS[0]}"
for who in "$A" "$B"; do
  echo "## workspace show as $who: $(as "$who" "$bin" workspace show --workspace ws-1 2>/dev/null)"
  echo "## the client as $who:"
  client "$who"
done
echo "## 3. $A exports its archived workspace: workspace export --workspace ws-1 --operator op-1 --to <file>"
as "$A" "$bin" workspace export --workspace ws-1 --operator op-1 --to "$W/export-a.jsonl" 2>&1 | cut -c1-300
echo "exit=${PIPESTATUS[0]}"
echo "the export holds $(wc -l < "$W/export-a.jsonl" 2>/dev/null) lines, $(wc -c < "$W/export-a.jsonl" 2>/dev/null) bytes; lines with 'zebrine harbor': $(grep -c 'zebrine harbor' "$W/export-a.jsonl" 2>/dev/null); lines with 'quagga harbor': $(grep -c 'quagga harbor' "$W/export-a.jsonl" 2>/dev/null); with $B's key: $(grep -c "$keyb" "$W/export-a.jsonl" 2>/dev/null)"
echo "## 4. $B exports, whose workspace is not archived:"
as "$B" "$bin" workspace export --workspace ws-1 --operator op-1 --to "$W/export-b.jsonl" 2>&1 | cut -c1-300
echo "exit=${PIPESTATUS[0]}"
echo "## 5. $A restores: workspace restore --workspace ws-1 --operator op-1"
as "$A" "$bin" workspace restore --workspace ws-1 --operator op-1 2>&1 | cut -c1-300
echo "exit=${PIPESTATUS[0]}"
echo "## the client as $A behind the restore:"
client "$A"
"${base[@]}" "$bin" stop > /dev/null
rm -rf "$W/data" "$W/payload"
