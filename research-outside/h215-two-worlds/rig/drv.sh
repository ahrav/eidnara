# Seat h215's driver: types into a tmux pane as a person does, runs a shell line inside a world, reads the proxy log.
# After seat h212's drv.sh (origin/eid-outside/eid-1/outside-h212-ergonomics), which follows h208's and h206's.
. /home/tsw/research/outside/rig/env.sh
MODEL=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
ML=$R/proxy/model-requests.jsonl
nreq() { [ -f "$ML" ] && wc -l < "$ML" || echo 0; }
type_in() { tm "$1" send-keys -t "$2" -l "$3"; sleep 0.4; tm "$1" send-keys -t "$2" Enter; }
# say <who> <pane> <label> <text>: one typed turn; waits for the conversation request that carried it, saves the screen.
say() {
  local who=$1 ses=$2 label=$3 text=$4 before; before=$(nreq)
  local key=${text:0:48} seq="" i
  echo "$(date -u +%T) $who $ses $label typed: $text" >> $R/shots/typed.log
  type_in "$who" "$ses" "$text"
  for i in $(seq 1 ${SAYTRIES:-120}); do
    seq=$(tail -n +$((before+1)) "$ML" 2>/dev/null | jq -r --arg t "$key" 'select(.kind=="conversation" and (.lastUser|contains($t))) | .seq' 2>/dev/null | tail -1)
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
# shl <who> <label> <command...>: a shell line of that person, run inside the world (a window of its tmux server); output under runs/.
shl() {
  local who=$1 label=$2 i; shift 2
  echo "$(date -u +%T) $who shell $label typed: $*" >> $R/shots/typed.log
  rm -f $S/done/$label; printf '%s\n' "$*" > $S/cmd/$label.sh
  tm "$who" new-window -d -n "$label" "bash $S/cmd/$label.sh > $R/runs/$label.txt 2>&1; echo \"exit \$?\" >> $R/runs/$label.txt; touch $S/done/$label"
  for i in $(seq 1 ${SHLTRIES:-900}); do [ -f $S/done/$label ] && break; sleep 0.2; done
  [ -f $S/done/$label ] || echo "(the rig stopped waiting)" >> $R/runs/$label.txt
}
# popen <who> <pane> <dir> [wait]: a Pi session in a new tmux session of that world
popen() { tm "$1" new-session -d -s "$2" -x 150 -y 50 -c "$3"; sleep 0.3; tm "$1" send-keys -t "$2" "pi --model $MODEL" Enter; sleep ${4:-8}; }
pclose() { tm "$1" send-keys -t "$2" C-d; sleep 3; tm "$1" kill-session -t "$2" 2>/dev/null; }
calls() { jq -c --argjson n "$1" 'select(.seq>$n)|{seq,at:(.at|.[11:19]),kind,ua:(.userAgent|.[0:24]),last:(.lastUser|.[0:70])}' "$ML"; }
kinds() { jq -r --argjson n "${1:-0}" 'select(.seq>$n)|.kind' "$ML" | sort | uniq -c; }
# the <project-memory> block of request N of the proxy (system and messages together)
block() { jq -r --argjson n "$1" 'select(.seq==$n)|(.system+"\n"+.messages)' "$ML" | awk '/<project-memory>/{p=1} p{print} /<\/project-memory>/{p=0}'; }
# store reads (read-only), for the seat's counts beside what the product's own commands say
sq() { local d=$1; shift; sqlite3 -readonly "file:$d/eidnara/context/store.db?mode=ro" "$@"; }
waiting() { sq "$1" "select count(*) from memory_capture_jobs where commit_seq is null and abandoned_at_ms is null;"; }
settle() { local d=$1 n=${2:-90} i; for i in $(seq 1 $n); do [ "$(waiting $d 2>/dev/null)" = "0" ] && { sleep 2; [ "$(waiting $d 2>/dev/null)" = "0" ] && return 0; }; sleep 1; done; echo "still waiting: $(waiting $d)"; return 1; }
dlog() { cat $1/.eidnara-coordination/eidnara.log 2>/dev/null; }
