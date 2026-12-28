# Seat h214's driver: types into a tmux pane as a person does and reads the proxy's log.
# After seat h210's and h212's drv.sh (which follow h208's and h206's).
. /home/tsw/research/outside/rig/env.sh
ML=$R/proxy/model-requests.jsonl
MODEL=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
W=$H/work/orchard
nreq() { [ -f $ML ] && wc -l < $ML || echo 0; }
shot() { tm capture-pane -p -t "$1" | sed -e 's/[[:space:]]*$//' | cat -s; }
type_in() { tm send-keys -t "$1" -l "$2"; sleep 0.4; tm send-keys -t "$1" Enter; }
stamp() { echo "$(date -u +%T) $*" >> $R/shots/typed.log; }
# say <pane> <label> <text>: one typed turn; waits for the conversation request that carried it and saves the screen.
say() {
  local ses=$1 label=$2 text=$3 before; before=$(nreq)
  local key=${text:0:48} seq="" i
  stamp "$ses $label typed: $text"
  type_in "$ses" "$text"
  for i in $(seq 1 120); do
    seq=$(tail -n +$((before+1)) $ML 2>/dev/null | jq -r --arg t "$key" 'select(.kind=="conversation" and (.lastUser|contains($t))) | .seq' 2>/dev/null | tail -1)
    [ -n "$seq" ] && break; sleep 0.5
  done
  sleep ${SAYWAIT:-2}; shot "$ses" > $R/shots/$label.txt
  stamp "$ses $label seq=${seq:-NONE}"
  echo "$label seq=${seq:-NONE}"
  LASTSEQ=$seq
}
# cmd <pane> <label> <text> [wait]: a typed command of the product (no model request is expected); saves the screen.
cmd() {
  local ses=$1 label=$2 text=$3 wait=${4:-4}
  stamp "$ses $label typed: $text"
  type_in "$ses" "$text"; sleep "$wait"; shot "$ses" > $R/shots/$label.txt
}
# shl <label> <command...>: a shell line of the person, typed outside a harness; output saved under runs/.
shl() {
  local label=$1; shift
  stamp "shell $label typed: $*"
  ( u bash -c "$*" ) > $R/runs/$label.txt 2>&1; echo "exit $?" >> $R/runs/$label.txt
}
# open a harness in a pane of its own: popen <pane> <dir> [pi args] ; oopen <pane> <dir> [opencode args]
popen() { local p=$1 d=$2; shift 2; stamp "$p opened: (in ${d#$H/}) pi --model $MODEL $*"; tm new-session -d -s "$p" -x 160 -y 50 -c "$d"; sleep 0.3; tm send-keys -t "$p" "pi --model $MODEL $*" Enter; sleep ${OPENWAIT:-8}; }
oopen() { local p=$1 d=$2; shift 2; stamp "$p opened: (in ${d#$H/}) opencode $*"; tm new-session -d -s "$p" -x 160 -y 50 -c "$d"; sleep 0.3; tm send-keys -t "$p" "opencode $*" Enter; sleep ${OPENWAIT:-10}; }
pclose() { stamp "$1 closed (Ctrl-D)"; tm send-keys -t "$1" C-d; sleep 3; tm kill-session -t "$1" 2>/dev/null; }
oclose() { stamp "$1 closed (/exit)"; type_in "$1" '/exit'; sleep 3; tm kill-session -t "$1" 2>/dev/null; }
kinds() { jq -r --argjson n "${1:-0}" 'select(.seq>$n)|.kind' $ML | sort | uniq -c; }
calls() { jq -c --argjson n "$1" 'select(.seq>$n)|{seq,at:(.at|.[11:19]),kind,ua:(.userAgent|.[0:24]),last:(.lastUser|.[0:70])}' $ML; }
# the <project-memory> block of request N as the proxy holds it (system and messages together)
block() { jq -r --argjson n "$1" 'select(.seq==$n)|(.system+"\n"+.messages)' $ML | awk '/<project-memory>/{p=1} p{print} /<\/project-memory>/{p=0}'; }
docs() { jq -r --argjson n "$1" 'select(.seq==$n)|(.system+"\n"+.messages)' $ML | awk '/<project-docs>/{p=1} p{print} /<\/project-docs>/{p=0}'; }
# which of the seat's rule sentences request N holds: held <seq> prints their ids (rig/rules.tsv: id<TAB>sentence)
held() { local n=$1 all; all=$(jq -r --argjson n "$n" 'select(.seq==$n)|(.system+"\n"+.messages)' $ML); local b; b=$(printf '%s' "$all" | awk '/<project-memory>/{p=1} p{print} /<\/project-memory>/{p=0}'); while IFS=$'\t' read -r id text; do if printf '%s' "$b" | grep -qF -- "$text"; then printf '%s ' "$id"; fi; done < $R/rig/rules.tsv; echo; }
# store reads (read-only), for the seat's counts beside what the product's own commands say
sq() { sqlite3 -readonly "file:$H/.local/share/eidnara/context/store.db?mode=ro" "$@"; }
waiting() { sq "select count(*) from memory_capture_jobs where commit_seq is null and abandoned_at_ms is null;"; }
settle() { local n=${1:-90} i; for i in $(seq 1 $n); do [ "$(waiting 2>/dev/null)" = "0" ] && { sleep 2; [ "$(waiting 2>/dev/null)" = "0" ] && return 0; }; sleep 1; done; echo "still waiting: $(waiting)"; return 1; }
dlog() { cat $H/.local/share/.eidnara-coordination/eidnara.log 2>/dev/null; }
# ocmd <pane> <label> <text> [wait]: a command of the product typed in OpenCode. A command with no argument is chosen
# from OpenCode's list with the first Enter and sent with the second; one with arguments goes with one Enter.
ocmd() {
  local ses=$1 label=$2 text=$3 wait=${4:-5}
  stamp "$ses $label typed: $text"
  type_in "$ses" "$text"
  case "$text" in *" "*) ;; *) sleep 1; tm send-keys -t "$ses" Enter;; esac
  sleep "$wait"; shot "$ses" > $R/shots/$label.txt
}
# the real <project-memory> block of request N (the line that opens it stands alone)
pm() { jq -r --argjson n "$1" 'select(.seq==$n)|(.system+"\n"+.messages)' $ML | awk '/^<project-memory/{p=1} p{print} /^<\/project-memory>/{p=0}'; }
# held <seq>, corrected 22:17 UTC: reads the real block alone (pm), since a request with no block held the typed line itself
held() { local n=$1 b; b=$(pm "$n"); while IFS=$'\t' read -r id text; do if printf '%s' "$b" | grep -qF -- "$text"; then printf '%s ' "$id"; fi; done < $R/rig/rules.tsv; echo; }
