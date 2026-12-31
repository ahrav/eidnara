# Seat h393's driver: types into a tmux pane as a person does and reads that person's proxy log.
# After seat h239's drv.sh (origin/eid-outside/eid-1/outside-h239-usability), which follows h208's and h214's.
. /home/tsw/research/outside/rig/env.sh
MODEL=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
ml() { echo $R/proxy-$1/model-requests.jsonl; }
nreq() { [ -f "$(ml $1)" ] && wc -l < "$(ml $1)" || echo 0; }
type_in() { tm "$1" send-keys -t "$2" -l "$3"; sleep 0.4; tm "$1" send-keys -t "$2" Enter; }
stamp() { echo "$(date -u +%T) $*" >> $R/shots/typed.log; }
# say <who> <pane> <label> <text>: one typed turn; waits for the conversation request that carried it and saves the screen.
say() {
  local who=$1 ses=$2 label=$3 text=$4 before; before=$(nreq $who)
  local key=${text:0:48} seq="" i
  stamp "$who $ses $label typed: $text"
  type_in "$who" "$ses" "$text"
  for i in $(seq 1 120); do
    seq=$(tail -n +$((before+1)) "$(ml $who)" 2>/dev/null | jq -r --arg t "$key" 'select(.kind=="conversation" and (.lastUser|contains($t))) | .seq' 2>/dev/null | tail -1)
    [ -n "$seq" ] && break; sleep 0.5
  done
  sleep ${SAYWAIT:-2}; shot "$who" "$ses" > $R/shots/$label.txt
  stamp "$who $ses $label seq=${seq:-NONE}"
  echo "$label seq=${seq:-NONE}"
  LASTSEQ=$seq
}
# cmd <who> <pane> <label> <text> [wait]: a typed command of the product (no model request is expected); saves the screen.
cmd() {
  local who=$1 ses=$2 label=$3 text=$4 wait=${5:-4}
  stamp "$who $ses $label typed: $text"
  type_in "$who" "$ses" "$text"; sleep "$wait"; shot "$who" "$ses" > $R/shots/$label.txt
}
# shl <who> <label> <command...>: a shell line of the person, typed outside a harness; output saved under runs/.
shl() {
  local who=$1 label=$2; shift 2
  stamp "$who shell $label typed: $*"
  ( as $who bash -c "$*" ) > $R/runs/$label.txt 2>&1; echo "exit $?" >> $R/runs/$label.txt
}
# popen <who> <pane> <dir> [pi args]
popen() {
  local who=$1 p=$2 d=$3 pd; shift 3; pd=$(pd_of $who)
  stamp "$who $p opened: (in $d; XDG_DATA_HOME=$(dh_of $who) PI_CODING_AGENT_DIR=${pd:-unset}) pi --model $MODEL $*"
  tm "$who" new-session -d -s "$p" -x 150 -y 50 -c "$d"; sleep 0.3
  tm "$who" send-keys -t "$p" "pi --model $MODEL $*" Enter; sleep ${OPENWAIT:-8}
}
pclose() { stamp "$1 $2 closed (Ctrl-D)"; tm "$1" send-keys -t "$2" C-d; sleep 3; tm "$1" kill-session -t "$2" 2>/dev/null; }
calls() { jq -c --argjson n "$2" 'select(.seq>$n)|{seq,at:(.at|.[11:19]),kind,ua:(.userAgent|.[0:24]),last:(.lastUser|.[0:70])}' "$(ml $1)"; }
kinds() { jq -r --argjson n "${2:-0}" 'select(.seq>$n)|.kind' "$(ml $1)" | sort | uniq -c; }
# the <project-memory> block of request N of that person's proxy (the line that opens it stands alone)
pm() { jq -r --argjson n "$2" 'select(.seq==$n)|(.system+"\n"+.messages)' "$(ml $1)" | awk '/^<project-memory/{p=1} p{print} /^<\/project-memory>/{p=0}'; }
# whole request N as the model was sent it
whole() { jq -r --argjson n "$2" 'select(.seq==$n)|(.system+"\n"+.messages)' "$(ml $1)"; }
# the made-up words of each person, and a count of them in a text on standard input
MW="quillfeather saltmarsh umberfall cinderwick dovetail heronsgate larkspur mistlethrush rookwood vesperlane yarrowgate zephyrmoor"
OW="brackenmoor thistledown gravelhythe pewterlow foxglove ironbarrow nettlecombe oxlip sedgewick wrenfield wyvernreach alderwick birchholt"
words() { local t w out=""; t=$(cat); for w in $MW; do printf '%s' "$t" | grep -q -- "$w" && out="$out M:$w"; done; for w in $OW; do printf '%s' "$t" | grep -q -- "$w" && out="$out O:$w"; done; echo "${out:- (none of either)}"; }
# count of lines that hold a word of mira's / of otto's in a file
mcount() { grep -c -E "$(echo $MW | tr ' ' '|')" "$1" 2>/dev/null; }
ocount() { grep -c -E "$(echo $OW | tr ' ' '|')" "$1" 2>/dev/null; }
# store reads (read-only), for the seat's counts beside what the product's own commands say
sq() { local who=$1; shift; sqlite3 -readonly "file:$(dh_of $who)/eidnara/context/store.db?mode=ro" "$@"; }
waiting() { sq "$1" "select count(*) from memory_capture_jobs where commit_seq is null and abandoned_at_ms is null;"; }
settle() { local who=$1 n=${2:-90} i; for i in $(seq 1 $n); do [ "$(waiting $who 2>/dev/null)" = "0" ] && { sleep 2; [ "$(waiting $who 2>/dev/null)" = "0" ] && return 0; }; sleep 1; done; echo "still waiting: $(waiting $who)"; return 1; }
dlog() { cat $(dh_of $1)/.eidnara-coordination/eidnara.log 2>/dev/null; }
# the last tool result that this person's harness sent back
lasttool() { tail -n 1 $R/proxy-$1/tool-results.jsonl 2>/dev/null | jq -r '.results[].toolResult.content[]?|(.text // (.json|tostring))' 2>/dev/null; }
# delete_in_pi <who> <pane> <needle>: in an open Pi, /resume, show paths, move to the line that holds <needle>,
# Ctrl+D, Enter (Pi deletes its file of that session), Escape. Echoes the line it chose.
delete_in_pi() {
  local who=$1 p=$2 needle=$3 idx line
  stamp "$who $p typed: /resume (to delete in Pi the session whose file name holds $needle)"
  type_in "$who" "$p" "/resume"; sleep 3
  tm "$who" send-keys -t "$p" C-p; sleep 1.5
  idx=$(shot "$who" "$p" | grep -E '^(›| ) daily ' | grep -n -- "$needle" | head -1 | cut -d: -f1)
  if [ -z "$idx" ]; then echo "delete_in_pi: no line holds $needle"; tm "$who" send-keys -t "$p" Escape; return 1; fi
  local i; for i in $(seq 2 $idx); do tm "$who" send-keys -t "$p" Down; sleep 0.2; done; sleep 0.4
  line=$(shot "$who" "$p" | grep '^›' | head -1)
  tm "$who" send-keys -t "$p" C-d; sleep 1; tm "$who" send-keys -t "$p" Enter; sleep 2
  tm "$who" send-keys -t "$p" Escape; sleep 1
  stamp "$who $p /resume: chose [$line], Ctrl+D, Enter"
  echo "chose: $line" | cut -c1-200
}
# OpenCode (after h239's drv.sh): oopen <who> <pane> <dir> [opencode args]; ocmd types a command of the product; oclose.
oopen() { local who=$1 p=$2 d=$3; shift 3; stamp "$who $p opened: (in $d; XDG_DATA_HOME=$(dh_of $who)) opencode $*"; tm "$who" new-session -d -s "$p" -x 150 -y 50 -c "$d"; sleep 0.3; tm "$who" send-keys -t "$p" "opencode $*" Enter; sleep ${OPENWAIT:-10}; }
ocmd() {
  local who=$1 ses=$2 label=$3 text=$4 wait=${5:-5}
  stamp "$who $ses $label typed: $text"
  type_in "$who" "$ses" "$text"
  case "$text" in *" "*) ;; *) sleep 1; tm "$who" send-keys -t "$ses" Enter;; esac
  sleep "$wait"; shot "$who" "$ses" > $R/shots/$label.txt
}
oclose() { stamp "$1 $2 closed (/exit)"; type_in "$1" "$2" '/exit'; sleep 3; tm "$1" kill-session -t "$2" 2>/dev/null; }
