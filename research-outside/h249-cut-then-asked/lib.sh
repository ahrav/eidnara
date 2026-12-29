# lib.sh: helpers of seat h249 (outside-explore-fields). Sourced by the sweep scripts.
# Every daemon here is the tip's fixture daemon (direct_host_fixture of 532923fca, debug build)
# under a data root of its own below the seat's scratch directory.
S=$(cat "$HOME/research/outside/scratch-path.txt")
REPO=/data/tsw/checkout
H=$REPO/target/debug/eidnara-host
FX=$REPO/target/debug/examples/direct_host_fixture
OUT=$HOME/research/outside

# envrun ROOT cmd...: the command in an environment that holds the root and nothing of the login.
envrun() { local root=$1; shift; env -i PATH=/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$root" "$@"; }
host() { local root=$1; shift; envrun "$root" "$H" "$@"; }

# start_daemon ROOT: starts the fixture daemon on ROOT, waits for its ready line, prints its pid. The fixture is
# exec'ed in the background job itself, so ROOT.pid holds the daemon's own process id. (A first form of this
# function started it through a shell function and recorded that shell's id; stop_daemon then ended the shell
# alone. Every run kept in results/ was made with this form.)
start_daemon() {
  local root=$1 n
  mkdir -p "$root" "$S/cfg" "$S/home"; chmod 700 "$root"
  n=$(date +%s%N)
  ( cd "$S" && exec nohup env -i PATH=/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$root" "$FX" --state-root "$root" ) > "$root.out.$n" 2>> "$root.err" < /dev/null &
  echo $! > "$root.pid"
  local i=0
  while ! grep -q '"status":"ready"' "$root.out.$n" 2>/dev/null; do
    i=$((i+1)); if [ $i -gt 600 ]; then echo "daemon not ready: $root" >&2; return 1; fi
    sleep 0.05
  done
  mkdir -p "$root/eidnara"; : > "$root/eidnara/portable-seeding.marker"
  cat "$root.pid"
}
# stop_daemon ROOT: ends the daemon this library started on ROOT (SIGKILL) and waits until it is gone.
stop_daemon() {
  local root=$1 pid; pid=$(cat "$root.pid" 2>/dev/null) || return 0
  kill -KILL "$pid" 2>/dev/null
  while kill -0 "$pid" 2>/dev/null; do sleep 0.02; done
}
# wait_store ROOT: sends a throwaway put until the store behind a fresh daemon takes it (store_starting ends).
wait_store() {
  local root=$1 i=0
  until host "$root" gateway --seed "$(put_stmt ws-warm warm "the warmup rule")" 2>/dev/null | grep -q object_id; do
    i=$((i+1)); [ $i -gt 600 ] && { echo "store not ready: $root" >&2; return 1; }; sleep 0.1
  done
}

DB() { echo "$1/eidnara/context/kernel/kernel.sqlite"; }
# q ROOT SQL: one read-only query of the kernel store.
q() { sqlite3 -readonly "$(DB "$1")" "$2" 2>&1; }
# rows_with ROOT WORD: decisions whose stored text holds WORD: all|live.
rows_with() { q "$1" "select count(*), coalesce(sum(invalidated_commit_seq is null),0) from decisions where cast(decision_payload as text) like '%$2%';"; }

# seeding statements
put_stmt() { printf '{"workspace":"%s","existing_project":false,"write":{"put":{"name":"%s","memory":{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$1" "$2" "$3"; }
correct_stmt() { printf '{"workspace":"%s","existing_project":false,"write":{"correct":{"predecessor":{"object_id":"%s","revision":%s},"memory":{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$1" "$2" "$3" "$4"; }
retire_stmt() { printf '{"workspace":"%s","existing_project":false,"write":{"retire":{"memory":{"object_id":"%s","revision":%s}}}}' "$1" "$2" "$3"; }

# nap SECONDS: a wait that forks nothing (a read with a timeout on a pipe that never has data), so that a cut
# lands within about a tenth of a millisecond of its delay.
exec {NAPFD}<> <(:)
nap() { read -r -t "$1" -u "$NAPFD" _ || true; }

# cut_caller3 ROOT DELAY_S TAG cmd...: starts the command, stops it DELAY_S later (SIGSTOP), gives the daemon one
# second to finish what it was sent, and ends the command (SIGKILL). Leaves TAG.out, TAG.err, TAG.st. The command is
# exec'ed in the background job itself, so the job's process id is the command's own. (Two earlier forms stopped a
# shell in front of the command; their runs are not among the results.)
cut_caller3() {
  local root=$1 delay=$2 tag=$3; shift 3
  ( exec env -i PATH=/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$root" "$@" ) > "$tag.out" 2> "$tag.err" &
  local pid=$!
  nap "$delay"
  if kill -STOP "$pid" 2>/dev/null; then
    sleep 1
    kill -KILL "$pid" 2>/dev/null
    wait "$pid" 2>/dev/null; echo "cut:$?" > "$tag.st"
  else
    wait "$pid" 2>/dev/null; echo "finished:$?" > "$tag.st"
  fi
}
