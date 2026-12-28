# Seat h210's driver: types into a tmux pane as a person does and reads the proxy's log. After seat h206's drv.sh.
# TMX names the tmux in use: `tmp` (under the seat's clock) while the project is laid, `tm` (real clock) afterwards.
. /data/tsw/tmp/h210.VqGLvf/rig/env.sh
ML=$S/proxy/model-requests.jsonl
MODEL=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
TMX=${TMX:-tm}
nreq() { [ -f $ML ] && wc -l < $ML || echo 0; }
shot() { $TMX capture-pane -p -t "$1" | sed -e 's/[[:space:]]*$//' | cat -s; }
type_in() { $TMX send-keys -t "$1" -l "$2"; sleep 0.4; $TMX send-keys -t "$1" Enter; }
stamp() { echo "$(date -u +%T) [$(cat $S/rig/clock-offset 2>/dev/null)] $*" >> $S/shots/typed.log; }
# say <pane> <label> <text>: one typed turn; waits for the conversation request that carried it and saves the screen.
say() {
  local ses=$1 label=$2 text=$3 before; before=$(nreq)
  local key=${text:0:48} seq=""
  stamp "$ses $label typed: $text"
  type_in "$ses" "$text"
  for i in $(seq 1 120); do
    seq=$(tail -n +$((before+1)) $ML 2>/dev/null | jq -r --arg t "$key" 'select(.kind=="conversation" and (.lastUser|contains($t))) | .seq' 2>/dev/null | tail -1)
    [ -n "$seq" ] && break; sleep 0.5
  done
  sleep ${SAYWAIT:-2}; shot "$ses" > $S/shots/$label.txt
  stamp "$ses $label seq=${seq:-NONE}"
  LASTSEQ=$seq
}
# cmd <pane> <label> <text> [wait]: a typed command of the product (no model request is expected); saves the screen.
cmd() {
  local ses=$1 label=$2 text=$3 wait=${4:-4}
  stamp "$ses $label typed: $text"
  type_in "$ses" "$text"; sleep "$wait"; shot "$ses" > $S/shots/$label.txt
}
# open a harness in a pane of its own: popen <pane> <dir> [pi args] ; oopen <pane> <dir> [opencode args]
popen() { local p=$1 d=$2; shift 2; $TMX new-session -d -s "$p" -x 160 -y 50 -c "$d"; sleep 0.3; $TMX send-keys -t "$p" "pi --model $MODEL $*" Enter; sleep 8; }
oopen() { local p=$1 d=$2; shift 2; $TMX new-session -d -s "$p" -x 160 -y 50 -c "$d"; sleep 0.3; $TMX send-keys -t "$p" "opencode $*" Enter; sleep 10; }
pclose() { $TMX send-keys -t "$1" C-d; sleep 3; $TMX kill-session -t "$1" 2>/dev/null; }
oclose() { type_in "$1" '/exit'; sleep 3; $TMX kill-session -t "$1" 2>/dev/null; }
kinds() { jq -r --argjson n "${1:-0}" 'select(.seq>$n)|.kind' $ML | sort | uniq -c; }
# the <project-memory> block of request N as the proxy holds it (system and messages together)
block() { jq -r --argjson n "$1" 'select(.seq==$n)|(.system+"\n"+.messages)' $ML | awk '/<project-memory>/{p=1} p{print} /<\/project-memory>/{p=0}'; }
# which of the seat's rule sentences request N holds: held <seq> prints the ids
held() { local n=$1 b; b=$(block "$n"); while IFS=$'\t' read -r id text key; do if printf '%s' "$b" | grep -qF -- "$text"; then printf '%s ' "$id"; fi; done < $S/rig/rules.tsv; echo; }
# store reads (read-only), for the seat's counts beside what the product's own commands say
sq() { sqlite3 -readonly "file:$S/d/eidnara/context/store.db?mode=ro" "$@"; }
waiting() { sq "select count(*) from memory_capture_jobs where commit_seq is null and abandoned_at_ms is null;"; }
settle() { local n=${1:-90}; for i in $(seq 1 $n); do [ "$(waiting 2>/dev/null)" = "0" ] && { sleep 2; [ "$(waiting 2>/dev/null)" = "0" ] && return 0; }; sleep 1; done; echo "still waiting: $(waiting)"; return 1; }
dlog() { cat $S/d/.eidnara-coordination/eidnara.log 2>/dev/null; }
rule() { awk -F'\t' -v id="$1" '$1==id{print $2}' $S/rig/rules.tsv; }
