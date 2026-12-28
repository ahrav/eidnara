# Seat h197's driver: pastes into a harness's terminal as a person does and reads the proxy's log.
. ~/research/outside/rig/env.sh
ML=$S/proxy/model-requests.jsonl
TL=$S/proxy/tool-results.jsonl
MODEL=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
nconv() { jq -c 'select(.caller=="conversation" and ((.system|contains("title generator"))|not))' $ML 2>/dev/null | wc -l; }
ntool() { [ -f $TL ] && wc -l < $TL || echo 0; }
lastseq() { jq -r 'select(.caller=="conversation" and ((.system|contains("title generator"))|not)) | .seq' $ML | tail -1; }
# open <pane> pi|oc <project directory>
open() {
  mkdir -p "$3"; [ -d "$3/.git" ] || (cd "$3" && u git init -q .)
  tm new-session -d -s "$1" -x 150 -y 50 -c "$3"; sleep 0.3
  if [ "$2" = pi ]; then tm send-keys -t "$1" "pi --model $MODEL" Enter; sleep 9
  else tm send-keys -t "$1" "opencode -m $MODEL" Enter; sleep 11; fi
}
shut() { if [ "$2" = pi ]; then tm send-keys -t "$1" C-d; sleep 0.5; tm send-keys -t "$1" C-d; else tm send-keys -t "$1" -l '/exit'; sleep 0.5; tm send-keys -t "$1" Enter; fi; sleep 2; tm kill-session -t "$1" 2>/dev/null; }
# turn <pane> <label> <file with the text>: one typed turn, pasted whole (bracketed paste), then Enter.
# With a 4th argument "tool", waits for the tool's result and the answer behind it.
turn() {
  local pane=$1 label=$2 file=$3 before tb; before=$(nconv); tb=$(ntool)
  tm load-buffer -b h197 "$file"; tm paste-buffer -p -d -b h197 -t "$pane"; sleep 0.7; tm send-keys -t "$pane" Enter
  local want=$((before+1)); [ "${4:-}" = tool ] && want=$((before+2))
  for i in $(seq 1 120); do [ "$(nconv)" -ge "$want" ] && break; sleep 0.25; done
  sleep 1.2
  shot "$pane" > "$S/shots/$label.txt"
  echo "$(date -u +%T) $pane $label conv=$(nconv) seq=$(lastseq) tool=$(ntool) (was conv=$before tool=$tb) bytes=$(wc -c < "$file")" | tee -a $S/shots/turns.log
}
say() { local f; f=$(mktemp -p $S/t say.XXXX); printf '%s' "$3" > "$f"; turn "$1" "$2" "$f" "${4:-}"; rm -f "$f"; }
sq() { sqlite3 -readonly "file:$S/d/eidnara/context/store.db?mode=ro" "$@"; }
waiting() { sq "select count(*) from memory_capture_jobs where commit_seq is null and abandoned_at_ms is null;"; }
settle() { local n=${1:-120}; for i in $(seq 1 $n); do [ "$(waiting 2>/dev/null)" = "0" ] && { sleep 2; [ "$(waiting 2>/dev/null)" = "0" ] && return 0; }; sleep 1; done; echo "still waiting: $(waiting)"; return 1; }
