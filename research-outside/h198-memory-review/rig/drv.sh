# Seat h198's driver: types into a tmux pane as a person does and reads the proxy's log. Adapted from seat h185's drv.sh.
. /home/tsw/research/outside/rig/env.sh
ML=/home/tsw/research/outside/proxy/model-requests.jsonl
MODEL=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
nreq() { [ -f $ML ] && wc -l < $ML || echo 0; }
type_in() { tm send-keys -t "$1" -l "$2"; sleep 0.5; tm send-keys -t "$1" Enter; }
# say <pane> <label> <text>: one typed turn; waits for the conversation request that carried it and saves the screen.
say() {
  local ses=$1 label=$2 text=$3 before; before=$(nreq)
  local key=${text:0:48} seq=""
  echo "$(date -u +%T) $ses $label typed: $text" >> $S/shots/typed.log
  type_in "$ses" "$text"
  for i in $(seq 1 120); do
    seq=$(tail -n +$((before+1)) $ML 2>/dev/null | jq -r --arg t "$key" 'select(.kind=="conversation" and (.lastUser|contains($t))) | .seq' 2>/dev/null | tail -1)
    [ -n "$seq" ] && break; sleep 0.5
  done
  sleep 2.5; shot "$ses" > $S/shots/$label.txt
  echo "$(date -u +%T) $ses $label seq=${seq:-NONE}" | tee -a $S/shots/typed.log
  LASTSEQ=$seq
}
# open a harness in a pane of its own: popen <pane> <project> ; oopen <pane> <project>
popen() { tm new-session -d -s "$1" -x 150 -y 50 -c $S/p/$2; sleep 0.3; tm send-keys -t "$1" "pi --model $MODEL" Enter; sleep 8; }
oopen() { tm new-session -d -s "$1" -x 150 -y 50 -c $S/p/$2; sleep 0.3; tm send-keys -t "$1" 'opencode' Enter; sleep 10; }
pclose() { tm send-keys -t "$1" C-d; sleep 3; tm kill-session -t "$1" 2>/dev/null; }
oclose() { type_in "$1" '/exit'; sleep 3; tm kill-session -t "$1" 2>/dev/null; }
# the proxy's requests behind seq N, one line each
calls() { jq -c --argjson n "$1" 'select(.seq>$n)|{seq,at:(.at|.[11:19]),kind,ua:(.userAgent|.[0:24]),last:(.lastUser|.[0:70])}' $ML; }
kinds() { jq -r --argjson n "${1:-0}" 'select(.seq>$n)|.kind' $ML | sort | uniq -c; }
# store reads (read-only), for the seat's counts beside what the product's own commands say
sq() { sqlite3 -readonly "file:$S/d/eidnara/context/store.db?mode=ro" "$@"; }
waiting() { sq "select count(*) from memory_capture_jobs where commit_seq is null and abandoned_at_ms is null;"; }
settle() { local n=${1:-90}; for i in $(seq 1 $n); do [ "$(waiting 2>/dev/null)" = "0" ] && { sleep 2; [ "$(waiting 2>/dev/null)" = "0" ] && return 0; }; sleep 1; done; echo "still waiting: $(waiting)"; return 1; }
dlog() { cat $S/d/.eidnara-coordination/eidnara.log 2>/dev/null; }
