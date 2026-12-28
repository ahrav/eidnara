# Seat h185's driver: types into a tmux pane as a person does and reads the proxy's log.
. /data/tsw/tmp/h185.lktZ/env2.sh
ML=$S/proxy/model-requests.jsonl
nreq() { wc -l < $ML; }
type_in() { tm send-keys -t "$1" -l "$2"; sleep 0.5; tm send-keys -t "$1" Enter; }
# say <pane> <label> <text>: one typed turn; prints the seq of the conversation request that carried it.
say() {
  local ses=$1 label=$2 text=$3 before; before=$(nreq)
  local key=${text:0:48} seq=""
  echo "$(date -u +%T) $ses $label typed: $text" >> $S/shots2/typed.log
  type_in "$ses" "$text"
  for i in $(seq 1 180); do
    seq=$(tail -n +$((before+1)) $ML | jq -r --arg t "$key" 'select(.caller=="conversation" and (.lastUser|contains($t)) and ((.system|contains("title generator"))|not)) | .seq' 2>/dev/null | tail -1)
    [ -n "$seq" ] && break; sleep 0.5
  done
  sleep 1.5; shot "$ses" > $S/shots2/$label.a.txt; sleep 3.5; shot "$ses" > $S/shots2/$label.b.txt
  echo "$(date -u +%T) $ses $label seq=${seq:-NONE}" | tee -a $S/shots2/typed.log
  LASTSEQ=$seq
}
dg() { (cd ~/research/outside/rig && bun digest.ts "$@"); }
# store reads (read-only)
sq() { sqlite3 -readonly "file:$S/d2/eidnara/context/store.db?mode=ro" "$@"; }
waiting() { sq "select count(*) from memory_capture_jobs where commit_seq is null and abandoned_at_ms is null;"; }
# wait until no captured message waits to be read, at most $1 seconds
settle() { local n=${1:-90}; for i in $(seq 1 $n); do [ "$(waiting 2>/dev/null)" = "0" ] && { sleep 2; [ "$(waiting 2>/dev/null)" = "0" ] && return 0; }; sleep 1; done; echo "still waiting: $(waiting)"; return 1; }
# turn <n> : the next typed turn in each open session, then what each request held
turn() {
  local n; n=$(printf '%02d' "$1"); local text=${2:-"Step $1 of the day: note the tide table for pier $1."}
  say piL L-pi-T$n "$text"; local a=$LASTSEQ
  say ocL L-oc-T$n "$text"; local b=$LASTSEQ
  echo "T$n pi=$a oc=$b" >> $S/shots2/turns.log
  dg $a $b
}
# A second session that comes and goes: bopen pi|oc ; then say piB/ocB ... ; bclose pi|oc
bopen() {
  if [ "$1" = pi ]; then tm new-session -d -s piB -x 150 -y 50 -c $S/p2/acme; sleep 0.3; tm send-keys -t piB 'pi' Enter; sleep 7
  else tm new-session -d -s ocB -x 150 -y 50 -c $S/p2/acme; sleep 0.3; tm send-keys -t ocB 'opencode' Enter; sleep 9; fi
}
bclose() {
  if [ "$1" = pi ]; then tm send-keys -t piB C-d; sleep 2; tm kill-session -t piB
  else type_in ocB '/exit'; sleep 3; tm kill-session -t ocB; fi
}
mems() { sq "select count(*) from memory_capture_jobs" >/dev/null; }
# usage <tokens>: what the scripted model reports as input tokens for the two open sessions' requests
usage() { local t=$(mktemp -p $S/t2); jq --argjson n "$1" '.usage = {"second desk Pi session": $n, "second desk OpenCode session": $n}' $S/proxy/script.json > $t && mv $t $S/proxy/script.json; echo "usage of the open sessions: $1" >> $S/shots2/turns.log; }
calls() { jq -c --argjson n "$1" 'select(.seq>$n)|{seq,at:(.at|.[11:19]),caller,ua:(.userAgent|.[0:20]),last:(.lastUser|.[0:60])}' $ML; }
# ballast <n>: about 8 KB of made-up readings, one line, different for each n
ballast() { local i; for i in $(seq 1 190); do printf 'reading %d-%03d of pier %d: ebb %d.%d, flow %d.%d; ' "$1" "$i" "$1" $((i%7)) $((i%10)) $(((i+$1)%9)) $((i%4)); done; }
# sayb <pane> <label> <n> <text>: a typed sentence with a pasted log behind it
sayb() {
  local ses=$1 label=$2 n=$3 text=$4 before; before=$(nreq)
  local key=${text:0:48} seq=""
  echo "$(date -u +%T) $ses $label typed (with a pasted log of $(ballast $n | wc -c) bytes): $text" >> $S/shots2/typed.log
  tm send-keys -t "$ses" -l "$text "; sleep 0.3
  tm set-buffer -b h185 -- "$(ballast $n)"; tm paste-buffer -p -d -b h185 -t "$ses"; sleep 0.8; tm send-keys -t "$ses" Enter
  for i in $(seq 1 180); do
    seq=$(tail -n +$((before+1)) $ML | jq -r --arg t "$key" 'select(.caller=="conversation" and (.lastUser|contains($t)) and ((.system|contains("title generator"))|not)) | .seq' 2>/dev/null | tail -1)
    [ -n "$seq" ] && break; sleep 0.5
  done
  sleep 1.5; shot "$ses" > $S/shots2/$label.a.txt; sleep 3.5; shot "$ses" > $S/shots2/$label.b.txt
  echo "$(date -u +%T) $ses $label seq=${seq:-NONE}" | tee -a $S/shots2/typed.log
  LASTSEQ=$seq
}
# turnb <n>: the next typed turn in each open session, with a pasted log
turnb() {
  local n; n=$(printf '%02d' "$1"); local text="Step $1 of the day: file this tide log of pier $1."
  sayb piL L-pi-T$n "$1" "$text"; local a=$LASTSEQ
  sayb ocL L-oc-T$n "$1" "$text"; local b=$LASTSEQ
  echo "T$n pi=$a oc=$b" >> $S/shots2/turns.log
  dg $a $b
}
# before <label>: what the two open panes show after a change and ahead of the next typed turn
before() { sleep 2; shot piL > $S/shots2/$1-piL-before.txt; shot ocL > $S/shots2/$1-ocL-before.txt; echo "  before the next turn: pi footer: $(tail -1 $S/shots2/$1-piL-before.txt) | oc sidebar: $(grep -o 'Memories *[0-9]*' $S/shots2/$1-ocL-before.txt | tr -s ' ')"; }
# memid <words> [<from-seq>]: the object id of the newest block line that holds the words, in requests behind from-seq
memid() { jq -r --argjson n "${2:-0}" 'select(.seq>$n and .caller=="conversation") | .messages' $ML | grep -o "mem_[0-9a-f]\{32\}: User stated: .*$1" | tail -1 | cut -d: -f1; }
q() { grep -v 'rule text\|tags in'; }
