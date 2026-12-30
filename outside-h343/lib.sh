#!/bin/bash
# h343 case library: each case has a data root of its own under the scratch directory and one log.
# source lib.sh; case_begin <name>; ...; case_end
S=${H343_SCRATCH:-/data/tsw/tmp/h343.BxVxQW}
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
mkdir -p "$S/log"
T1='quorblax twin the harbor opens at six'
T2='vexillomancy says so'
MEM="{\"category\":\"FACT\",\"summary\":\"$T1\",\"rationale\":\"$T2\",\"source_kind\":\"user\",\"lineage\":\"eidnara_memory\"}"

say() { printf '%s\n' "$*" | tee -a "$LOG"; }
now() { date -u +%H:%M:%S.%3N; }
host() { "$HERE/host.sh" "$ROOT" "$@"; }

case_begin() {
  ROOT="$1"; LOG="$S/log/$1.log"; : > "$LOG"
  say "# case $1, begun $(date -u +%FT%TZ), build $(git -C "$HERE" rev-parse --short=10 HEAD), host $(uname -m)"
  host start --payload-dir "$S/$ROOT/payload" < /dev/null >> "$LOG" 2>&1
  touch "$S/$ROOT/data/eidnara/portable-seeding.marker"
}
case_end() {
  host stop >> "$LOG" 2>&1
  rm -rf "${S:?}/$ROOT"
  say "# case $ROOT ended $(date -u +%FT%TZ); its data root is removed"
}
restart() { say "[$(now)] RESTART"; host stop >/dev/null 2>&1; host start < /dev/null >/dev/null 2>&1; sleep 1; }

# seed <statement json>; prints and logs the answer, sets OID
seed() {
  local out; out=$(host gateway --seed "$1" 2>&1); say "[$(now)] SEED $1 -> $out"
  OID=$(printf '%s' "$out" | jq -r '.object_id // empty' 2>/dev/null)
  local n=0
  while printf '%s' "$out" | grep -q 'store_starting' && [ $n -lt 30 ]; do sleep 1; n=$((n+1)); out=$(host gateway --seed "$1" 2>&1); OID=$(printf '%s' "$out" | jq -r '.object_id // empty' 2>/dev/null); done
}
put() { # put <workspace> <name> [extra members such as "author":"alice","own":true,]
  seed "{\"workspace\":\"$1\",\"existing_project\":false,$3\"write\":{\"put\":{\"name\":\"$2\",\"memory\":$MEM}}}"
}
# ask <bind json> then request lines on standard input; logs the answers
ask() { local out; out=$(timeout 60 "$HERE/gw.sh" "$ROOT" "$1" 2>&1); printf '%s\n' "$out" | sed 's/^/    /' | cut -c1-600 | tee -a "$LOG"; }
bind1() { printf '{"request_id":"b","versions":[1],"workspace":"%s","principal":"%s","host_session":"s-1","sources":["memory"],"operations":["find","read"]}' "$1" "${2:-p-1}"; }
bind2() { printf '{"request_id":"b","versions":[2],"workspace":"%s","principal":"%s","host_session":"s-1","sources":["memory"],"operations":["find","read"]}' "$1" "${2:-p-1}"; }
# look <label> <workspace> <key> [principal] [version]
look() {
  local b; if [ "${5:-1}" = 2 ]; then b=$(bind2 "$2" "$4"); else b=$(bind1 "$2" "$4"); fi
  say "[$(now)] LOOK $1: workspace $2, key $3, principal ${4:-p-1}, version ${5:-1}"
  ask "$b" <<EOF | grep ANS
{"find":{"request_id":"f","handle":"@H","query":"quorblax","sources":["memory"],"limit":8,"deadline_ms":4000}}
{"read":{"request_id":"r","handle":"@H","source":"memory","key":"$3","revision":1,"deadline_ms":4000}}
EOF
}
show() { say "[$(now)] SHOW $*: $(host workspace show "$@" 2>/dev/null)"; }
# act <words...>: runs a workspace command once and logs its line and status
act() { local out; out=$(host workspace "$@" 2>/dev/null); say "[$(now)] ACT workspace $* -> ${out:-<no line>} (exit $?)"; ACT_OUT="$out"; }
# until_done <words...>: repeats the command each half second until it prints done, 60 s at most; logs each change
until_done() {
  local t0 last="" out n=0; t0=$(date +%s.%N)
  while [ $n -lt 120 ]; do
    out=$(host workspace "$@" 2>/dev/null)
    if [ "$out" != "$last" ]; then say "[$(now)] +$(printf '%.2f' "$(echo "$(date +%s.%N) - $t0" | bc)") s workspace $1 -> ${out:-<no line>}"; last="$out"; fi
    case "$out" in *'"state":"done"'*) return 0;; esac
    sleep 0.5; n=$((n+1))
  done
  say "[$(now)] still not done after 60 s"; return 1
}
dump() { say "[$(now)] DUMP $1"; "$HERE/dump.sh" "$ROOT" quorblax vexillomancy 2>&1 | cut -c1-260 | sed 's/^/    /' | tee -a "$LOG"; }
# live_evidence: how many evidence rows are live
live_evidence() { sqlite3 -readonly "$S/$ROOT/data/eidnara/context/kernel/kernel.sqlite" "select count(*) from evidence_meta where invalidated_commit_seq is null" 2>/dev/null; }
# wait_published <n>: waits until n evidence rows are live, 120 s at most, and logs how long it took
wait_published() {
  local t0 n=0; t0=$(date +%s.%N)
  while [ "$(live_evidence)" != "$1" ] && [ $n -lt 240 ]; do sleep 0.5; n=$((n+1)); done
  say "[$(now)] $(live_evidence) evidence rows live, $(printf '%.1f' "$(echo "$(date +%s.%N) - $t0" | bc)") s after the wait began (asked for $1)"
}
