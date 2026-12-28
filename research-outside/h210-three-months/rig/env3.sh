# Seat h210's second lab (a small project `kelp`, for the return's variants): `lab <home dir> <data dir>` sets
# `u`, `up`, `tm`, `tmp` for one user whose HOME is $S/<home dir> and whose data home is $S/<data dir>.
S=/data/tsw/tmp/h210.VqGLvf
lab() {
  HH=$1; DD=$2; INST=${3:-inst}
  UENV=(
    PATH=/opt/node/line-24/bin:$S/$INST/node_modules/.bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin
    HOME=$S/$HH XDG_DATA_HOME=$S/$DD XDG_CONFIG_HOME=$S/$HH/.config XDG_CACHE_HOME=$S/$HH/.cache XDG_STATE_HOME=$S/$HH/.local/state
    PI_CODING_AGENT_DIR=$S/$HH/.pi/agent
    TERM=xterm-256color LANG=C.UTF-8 SHELL=/bin/bash USER=tsw LOGNAME=tsw TMPDIR=$S/t${TT:-2}
    AWS_ACCESS_KEY_ID=AKIDBEDROCKONLYE2E AWS_SECRET_ACCESS_KEY=bedrock/only+e2e/secret AWS_SESSION_TOKEN=bedrock-only-e2e-session-token AWS_REGION=us-east-1
    AWS_BEDROCK_FORCE_HTTP1=1
    HTTPS_PROXY=http://127.0.0.1:18210 https_proxy=http://127.0.0.1:18210
    HTTP_PROXY=http://127.0.0.1:18210 http_proxy=http://127.0.0.1:18210
    ALL_PROXY=http://127.0.0.1:18210 all_proxy=http://127.0.0.1:18210
    NO_PROXY=127.0.0.1,localhost,::1 no_proxy=127.0.0.1,localhost,::1
    NODE_EXTRA_CA_CERTS=$S/proxy/cert.pem
    GIT_CONFIG_GLOBAL=$S/$HH/.gitconfig GIT_CONFIG_NOSYSTEM=1
  )
  PAST=(LD_PRELOAD=$S/rig/clock.so H210_CLOCK_FILE=$S/rig/clock-offset)
}
u() { env -i "${UENV[@]}" "$@"; }
up() { env -i "${UENV[@]}" "${PAST[@]}" "$@"; }
tm() { env -i "${UENV[@]}" tmux -L h210-$DD "$@"; }
tmp() { env -i "${UENV[@]}" "${PAST[@]}" tmux -L h210p-$DD "$@"; }
day() { echo $(( -86400 * $1 )) > $S/rig/clock-offset; sleep 1.2; up date -u '+clock reads %F %T UTC'; }
ML=$S/proxy/model-requests.jsonl
MODEL=amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0
nreq() { [ -f $ML ] && wc -l < $ML || echo 0; }
shot() { $TMX capture-pane -p -t "$1" | sed -e 's/[[:space:]]*$//' | cat -s; }
type_in() { $TMX send-keys -t "$1" -l "$2"; sleep 0.4; $TMX send-keys -t "$1" Enter; }
stamp() { echo "$(date -u +%T) [$(cat $S/rig/clock-offset 2>/dev/null)] lab2:$DD $*" >> $S/shots/typed.log; }
say() {
  local ses=$1 label=$2 text=$3 before; before=$(nreq)
  local key=${text:0:48} seq=""
  stamp "$ses $label typed: $text"
  type_in "$ses" "$text"
  for i in $(seq 1 60); do
    seq=$(tail -n +$((before+1)) $ML 2>/dev/null | jq -r --arg t "$key" 'select(.kind=="conversation" and (.lastUser|contains($t))) | .seq' 2>/dev/null | tail -1)
    [ -n "$seq" ] && break; sleep 0.5
  done
  sleep ${SAYWAIT:-2}; shot "$ses" > $S/shots/$label.txt
  stamp "$ses $label seq=${seq:-NONE}"
  LASTSEQ=$seq
}
cmd() { local ses=$1 label=$2 text=$3 wait=${4:-4}; stamp "$ses $label typed: $text"; type_in "$ses" "$text"; sleep "$wait"; shot "$ses" > $S/shots/$label.txt; }
popen() { local p=$1 d=$2; shift 2; $TMX new-session -d -s "$p" -x 160 -y 50 -c "$d"; sleep 0.3; $TMX send-keys -t "$p" "pi --model $MODEL $*" Enter; sleep 8; }
pclose() { $TMX send-keys -t "$1" C-d; sleep 3; $TMX kill-session -t "$1" 2>/dev/null; }
sq() { sqlite3 -readonly "file:$S/$DD/eidnara/context/store.db?mode=ro" "$@"; }
waiting() { sq "select count(*) from memory_capture_jobs where commit_seq is null and abandoned_at_ms is null;"; }
