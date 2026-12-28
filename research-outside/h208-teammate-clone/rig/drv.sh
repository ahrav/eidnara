# Seat h208's driver: types into a tmux pane as a person does and reads that person's proxy log. After seat h206's drv.sh.
. /home/tsw/research/outside/rig/env.sh
MODEL=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
ml() { echo $R/proxy-$1/model-requests.jsonl; }
nreq() { [ -f "$(ml $1)" ] && wc -l < "$(ml $1)" || echo 0; }
type_in() { tm "$1" send-keys -t "$2" -l "$3"; sleep 0.4; tm "$1" send-keys -t "$2" Enter; }
# say <who> <pane> <label> <text>: one typed turn; waits for the conversation request that carried it and saves the screen.
say() {
  local who=$1 ses=$2 label=$3 text=$4 before; before=$(nreq $who)
  local key=${text:0:48} seq="" i
  echo "$(date -u +%T) $who $ses $label typed: $text" >> $R/shots/typed.log
  type_in "$who" "$ses" "$text"
  for i in $(seq 1 120); do
    seq=$(tail -n +$((before+1)) "$(ml $who)" 2>/dev/null | jq -r --arg t "$key" 'select(.kind=="conversation" and (.lastUser|contains($t))) | .seq' 2>/dev/null | tail -1)
    [ -n "$seq" ] && break; sleep 0.5
  done
  sleep ${SAYWAIT:-2}; shot "$who" "$ses" > $R/shots/$label.txt
  echo "$(date -u +%T) $who $ses $label seq=${seq:-NONE}" | tee -a $R/shots/typed.log
  LASTSEQ=$seq
}
# cmd <who> <pane> <label> <text> [wait]: a typed command of the product (no model request is expected); saves the screen.
cmd() {
  local who=$1 ses=$2 label=$3 text=$4 wait=${5:-4}
  echo "$(date -u +%T) $who $ses $label typed: $text" >> $R/shots/typed.log
  type_in "$who" "$ses" "$text"; sleep "$wait"; shot "$who" "$ses" > $R/shots/$label.txt
}
popen() { tm "$1" new-session -d -s "$2" -x 150 -y 50 -c "$3"; sleep 0.3; tm "$1" send-keys -t "$2" "pi --model $MODEL" Enter; sleep ${4:-8}; }
oopen() { tm "$1" new-session -d -s "$2" -x 150 -y 50 -c "$3"; sleep 0.3; tm "$1" send-keys -t "$2" 'opencode' Enter; sleep ${4:-10}; }
pclose() { tm "$1" send-keys -t "$2" C-d; sleep 3; tm "$1" kill-session -t "$2" 2>/dev/null; }
oclose() { type_in "$1" "$2" '/exit'; sleep 3; tm "$1" kill-session -t "$2" 2>/dev/null; }
calls() { jq -c --argjson n "$2" 'select(.seq>$n)|{seq,at:(.at|.[11:19]),kind,ua:(.userAgent|.[0:24]),last:(.lastUser|.[0:70])}' "$(ml $1)"; }
kinds() { jq -r --argjson n "${2:-0}" 'select(.seq>$n)|.kind' "$(ml $1)" | sort | uniq -c; }
# the <project-memory> block of request N of that person's proxy (system and messages together)
block() { jq -r --argjson n "$2" 'select(.seq==$n)|(.system+"\n"+.messages)' "$(ml $1)" | awk '/<project-memory>/{p=1} p{print} /<\/project-memory>/{p=0}'; }
# store reads (read-only), for the seat's counts beside what the product's own commands say
sq() { local who=$1; shift; sqlite3 -readonly "file:$S/home/$who/.local/share/eidnara/context/store.db?mode=ro" "$@"; }
waiting() { sq "$1" "select count(*) from memory_capture_jobs where commit_seq is null and abandoned_at_ms is null;"; }
settle() { local who=$1 n=${2:-90} i; for i in $(seq 1 $n); do [ "$(waiting $who 2>/dev/null)" = "0" ] && { sleep 2; [ "$(waiting $who 2>/dev/null)" = "0" ] && return 0; }; sleep 1; done; echo "still waiting: $(waiting $who)"; return 1; }
dlog() { cat $S/home/$1/.local/share/.eidnara-coordination/eidnara.log 2>/dev/null; }
# sayp <who> <pane> <label> <file> <key>: one pasted turn (the file's text through tmux's bracketed paste, then Enter);
# waits for the conversation request whose last user text holds <key>.
sayp() {
  local who=$1 ses=$2 label=$3 file=$4 key=$5 before seq="" i; before=$(nreq $who)
  echo "$(date -u +%T) $who $ses $label pasted: $file ($(wc -l < $file) lines, $(wc -c < $file) bytes)" >> $R/shots/typed.log
  tm "$who" load-buffer -b h208 "$file"; tm "$who" paste-buffer -p -b h208 -t "$ses"; sleep 0.8; tm "$who" send-keys -t "$ses" Enter
  for i in $(seq 1 120); do
    seq=$(tail -n +$((before+1)) "$(ml $who)" 2>/dev/null | jq -r --arg t "$key" 'select(.kind=="conversation" and (.lastUser|contains($t))) | .seq' 2>/dev/null | tail -1)
    [ -n "$seq" ] && break; sleep 0.5
  done
  sleep ${SAYWAIT:-2}; shot "$who" "$ses" > $R/shots/$label.txt
  echo "$(date -u +%T) $who $ses $label seq=${seq:-NONE}" | tee -a $R/shots/typed.log
  LASTSEQ=$seq
}
# lastlist <shot file>: the last answer of /eidnara-memory-mark in a saved screen
lastlist() { local n; n=$(grep -n 'eidnara-memory-mark\]' "$1" | tail -1 | cut -d: -f1); sed -n "${n},\$p" "$1" | sed '/^──/,$d'; }
