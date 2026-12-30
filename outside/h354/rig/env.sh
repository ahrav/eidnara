# env.sh: the environment of every process this seat's rig starts (seat h354). Sourced by the other scripts.
# One data root a case, under the seat's scratch; a home and a configuration directory of the rig's own.
S=/data/tsw/tmp/h354.zNa8wu
REPO=/data/tsw/checkout
HOSTBIN=$REPO/target/release/eidnara-host
FIXTURE=$REPO/target/release/examples/direct_host_fixture
# run <root> <command...>: the command under the rig's environment and that data root
run() { local root=$1; shift; env -i PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/cfg XDG_DATA_HOME="$root" "$@"; }
host() { local root=$1; shift; run "$root" "$HOSTBIN" "$@"; }
# up <root>: start the fixture daemon on the root and wait for its ready line and for the store
up() {
  local root=$1; mkdir -p -m 700 "$root"
  ( cd "$S" && exec env -i PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/cfg XDG_DATA_HOME="$root" "$FIXTURE" --state-root "$root" > "$root.out" 2>> "$root.err" ) & echo $! > "$root.pid"
  for i in $(seq 1 600); do grep -q "\"status\":\"ready\"" "$root.out" 2>/dev/null && break; sleep 0.1; done
  grep -q '"status":"ready"' "$root.out" || { echo "daemon not ready"; return 1; }
  touch "$root/eidnara/portable-seeding.marker"
  for i in $(seq 1 600); do
    out=$(host "$root" gateway --seed '{"workspace":"ws-warm","existing_project":false,"write":{"put":{"name":"warm","memory":{"category":"FACT","summary":"the warmup rule","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' 2>&1)
    case "$out" in *object_id*) return 0;; esac; sleep 0.1
  done
  echo "store not ready: $out"; return 1
}
# down <root>: end the daemon this rig started on the root (SIGTERM, then a wait)
down() { local root=$1; local pid; pid=$(cat "$root.pid" 2>/dev/null) || return 0; kill "$pid" 2>/dev/null; for i in $(seq 1 100); do kill -0 "$pid" 2>/dev/null || break; sleep 0.1; done; kill -9 "$pid" 2>/dev/null; rm -f "$root.pid"; }
# seed <root> <label> <statement>: one seeding statement; prints the label, the statement, both streams and the status
seed() { local root=$1 label=$2 st=$3; echo "## $label"; echo "statement: $st"; local out err rc; out=$(host "$root" gateway --seed "$st" 2>"$S/.err"); rc=$?; echo "stdout: $out"; echo "stderr: $(cat $S/.err)"; echo "status: $rc"; }
mem() { printf '{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}' "$1"; }
# tool <root> <harness> <principal or -> <steps json>: the plugin's tool body in a process of its own
tool() { local root=$1; shift; run "$root" bun "$S/rig/tool.ts" "$root/eidnara/run/connection.json" "$@"; }
# cell <root> <label> <harness> <principal> <project> <session> <callid> <action> <args-json>: one tool call in a process of its own, then the workspace's count
cell() { local root=$1 label=$2 h=$3 pr=$4 proj=$5 se=$6 call=$7 act=$8 args=$9
  echo "## $label"; echo "call: harness=$h principal=$pr project=$proj session=$se toolCallId=$call action=$act args=$args"
  tool "$root" "$h" "$pr" "[{\"project\":\"$proj\",\"session\":\"$se\",\"kind\":\"memory\",\"toolCallId\":\"$call\",\"action\":\"$act\",\"args\":$args}]" 2>&1 | tail -1
  echo "count: $(host "$root" workspace show --workspace w --directory "$proj" 2>/dev/null)"; }
# markcell <root> <label> <harness> <principal> <project> <session> <line>: one mark command line in a process of its own, then the list's first line
markcell() { local root=$1 label=$2 h=$3 pr=$4 proj=$5 se=$6 line=$7
  echo "## $label"; echo "command: harness=$h principal=$pr project=$proj session=$se /eidnara-memory-mark $line"
  tool "$root" "$h" "$pr" "[{\"project\":\"$proj\",\"session\":\"$se\",\"kind\":\"mark\",\"line\":\"$line\"}]" 2>&1 | tail -1
  echo "count: $(host "$root" workspace show --workspace w --directory "$proj" 2>/dev/null)"; }
