# env.sh: the environment of every process that seat h463's rig starts, after seat h411's env.sh (which follows
# h395's, h383's, h354's and h249's). One data root a case under the seat's scratch directory, a home and a
# configuration directory of the rig's own; nothing of the login's configuration is read or written.
S=$(cat "$HOME/research/outside/scratch-path.txt")
REPO=/data/tsw/checkout
RIG=$HOME/research/outside/rig
OUT=$HOME/research/outside/results
# One build tree: the release binaries of the checkout's own target directory, copied by arm: the default branch's
# daemon for `tip` and `proto`, and for `store` the daemon with the seat's patch (store-form.patch).
HOSTBIN=$S/bin/tip/eidnara-host
FIXTURE=$S/bin/tip/direct_host_fixture
# The plugin's source that a driver process loads: the checkout's (the prototype, once the branch holds it), or the
# copy of the default branch's tip under the scratch directory (ARM=tip).
ARM=${ARM:-tip}
case "$ARM" in
  tip) PLUGIN_SRC=$S/tip/packages/opencode-plugin/src ;;
  proto) PLUGIN_SRC=$REPO/packages/opencode-plugin/src ;;
  store) PLUGIN_SRC=$S/store/packages/opencode-plugin/src; HOSTBIN=$S/bin/store/eidnara-host; FIXTURE=$S/bin/store/direct_host_fixture ;;
  *) echo "unknown ARM $ARM" >&2 ;;
esac

# run <root> <command...>: the command under the rig's environment and that data root
run() { local root=$1; shift; env -i PATH=/opt/node/line-24/bin:/usr/bin:/bin:$HOME/.bun/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$root" H463_PLUGIN_SRC="$PLUGIN_SRC" "$@"; }
host() { local root=$1; shift; run "$root" "$HOSTBIN" "$@"; }
# up <root>: start the fixture daemon on the root, wait for its ready line and for the store
up() {
  local root=$1 out i; mkdir -p -m 700 "$root" "$S/home" "$S/cfg"
  ( cd "$S" && exec env -i PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$root" "$FIXTURE" --state-root "$root" >> "$root.out" 2>> "$root.err" ) & echo $! > "$root.pid"
  for i in $(seq 1 600); do grep -q '"status":"ready"' "$root.out" 2>/dev/null && break; sleep 0.1; done
  grep -q '"status":"ready"' "$root.out" || { echo "daemon not ready: $root"; return 1; }
  touch "$root/eidnara/portable-seeding.marker"
  for i in $(seq 1 600); do
    out=$(host "$root" gateway --seed '{"workspace":"ws-warm","existing_project":false,"write":{"put":{"name":"warm","memory":{"category":"FACT","summary":"the warmup rule","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' 2>&1)
    case "$out" in *object_id*) return 0;; esac; sleep 0.1
  done
  echo "store not ready: $out"; return 1
}
# down <root>: end the daemon this rig started on the root (SIGTERM, then a wait, then SIGKILL of that same process id)
down() { local root=$1 pid i; pid=$(cat "$root.pid" 2>/dev/null) || return 0; kill "$pid" 2>/dev/null; for i in $(seq 1 100); do kill -0 "$pid" 2>/dev/null || break; sleep 0.1; done; kill -9 "$pid" 2>/dev/null; rm -f "$root.pid"; }
# tool <root> <harness> <principal or -> <steps json>: the plugin's tool body in a process of its own
tool() { local root=$1; shift; run "$root" bun "$RIG/tool.ts" "$root/eidnara/run/connection.json" "$@"; }
DB() { echo "$1/eidnara/context/kernel/kernel.sqlite"; }
# q <root> <sql>: one read-only query of the kernel store
q() { sqlite3 -readonly "$(DB "$1")" "$2" 2>&1; }
# rows_with <root> <word>: decisions whose stored text holds the word, as all|live
rows_with() { q "$1" "select count(*) || '|' || coalesce(sum(invalidated_commit_seq is null),0) from decisions where cast(decision_payload as text) like '%$2%';"; }
