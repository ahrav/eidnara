# env.sh: the environment of every process this seat's rig starts (seat h422, after seat h395's, which follows h383's and h354's).
# One data root a case, under the seat's scratch; a home and a configuration directory of the rig's own.
S=/data/tsw/tmp/h422.yRZDYV
REPO=/data/tsw/checkout
HOSTBIN=$REPO/target/release/eidnara-host
FIXTURE=$REPO/target/release/examples/direct_host_fixture
# run <root> <command...>: the command under the rig's environment and that data root
run() { local root=$1; shift; env -i PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/cfg XDG_DATA_HOME="$root" "$@"; }
host() { local root=$1; shift; run "$root" "$HOSTBIN" "$@"; }
# up <root>: start the fixture daemon on the root and wait for its ready line and for the store
up() {
  local root=$1; mkdir -p -m 700 "$root" "$S/home" "$S/cfg"
  ( cd "$S" && exec env -i PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/cfg XDG_DATA_HOME="$root" "$FIXTURE" --state-root "$root" >> "$root.out" 2>> "$root.err" ) & echo $! > "$root.pid"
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
seed() { local root=$1 label=$2 st=$3; echo "## $label"; echo "statement: $st"; local out rc; out=$(host "$root" gateway --seed "$st" 2>"$S/.err"); rc=$?; echo "stdout: $out"; echo "stderr: $(cat $S/.err)"; echo "status: $rc"; }
# tool <root> <harness> <principal or -> <steps json>: the plugin's tool body in a process of its own
tool() { local root=$1; shift; run "$root" bun "$S/rig/tool.ts" "$root/eidnara/run/connection.json" "$@"; }
# count <root> <project>: the workspace's count as the host command prints it
count() { host "$1" workspace show --workspace w --directory "$2" 2>/dev/null; }
# cell <root> <label> <harness> <principal> <project> <session> <callid> <action> <args-json>: one tool call in a process of its own, then the count
cell() { local root=$1 label=$2 h=$3 pr=$4 proj=$5 se=$6 call=$7 act=$8 args=$9
  echo "## $label"; echo "call: harness=$h principal=$pr project=$proj session=$se toolCallId=$call action=$act args=$args"
  tool "$root" "$h" "$pr" "[{\"project\":\"$proj\",\"session\":\"$se\",\"kind\":\"memory\",\"toolCallId\":\"$call\",\"action\":\"$act\",\"args\":$args}]" 2>&1 | tail -1
  echo "count: $(count "$root" "$proj")"; }
# ask <root> <label> <harness> <principal> <project> <session> <query>: one eidnara_search in a process of its own
ask() { local root=$1 label=$2 h=$3 pr=$4 proj=$5 se=$6 q=$7
  echo "## $label"; echo "search: harness=$h principal=$pr project=$proj session=$se query=$q"
  tool "$root" "$h" "$pr" "[{\"project\":\"$proj\",\"session\":\"$se\",\"kind\":\"search\",\"query\":\"$q\"}]" 2>&1 | tail -1; }
# markcell <root> <label> <harness> <principal> <project> <session> <line>: one mark command line in a process of its own, then the count
markcell() { local root=$1 label=$2 h=$3 pr=$4 proj=$5 se=$6 line=$7
  echo "## $label"; echo "command: harness=$h principal=$pr project=$proj session=$se /eidnara-memory-mark $line"
  tool "$root" "$h" "$pr" "[{\"project\":\"$proj\",\"session\":\"$se\",\"kind\":\"mark\",\"line\":\"$line\"}]" 2>&1 | tail -1
  echo "count: $(count "$root" "$proj")"; }
# listcell <root> <label> <harness> <principal> <project> <session> [page]: the list of /eidnara-memory-mark
listcell() { local root=$1 label=$2 h=$3 pr=$4 proj=$5 se=$6 page=${7:-1}
  echo "## $label"; echo "command: harness=$h principal=$pr project=$proj session=$se /eidnara-memory-mark list $page"
  tool "$root" "$h" "$pr" "[{\"project\":\"$proj\",\"session\":\"$se\",\"kind\":\"list\",\"page\":$page}]" 2>&1 | tail -1; }
# showcell <root> <label> <harness> <principal> <project> <session> <object id>: /eidnara-memory-mark show
showcell() { local root=$1 label=$2 h=$3 pr=$4 proj=$5 se=$6 id=$7
  echo "## $label"; echo "command: harness=$h principal=$pr project=$proj session=$se /eidnara-memory-mark show $id"
  tool "$root" "$h" "$pr" "[{\"project\":\"$proj\",\"session\":\"$se\",\"kind\":\"show\",\"objectId\":\"$id\"}]" 2>&1 | tail -1; }
# mcp <root> <bind json> <calls json>: the real tool mode, one server a call list
mcp() { local root=$1 bind=$2 calls=$3; run "$root" bun "$S/rig/mcp.ts" "$HOSTBIN" "$bind" "$calls"; }
# cmdcell <root> <label> <harness> <principal> <project> <session> <line> [yes|no]: the words a person types behind /eidnara-memory-mark, in a process of its own, then the count
cmdcell() { local root=$1 label=$2 h=$3 pr=$4 proj=$5 se=$6 line=$7 confirm=$8
  echo "## $label"; echo "typed: harness=$h principal=$pr project=$proj session=$se /eidnara-memory-mark $line${confirm:+   (a dialog answers $confirm)}"
  local step; step=$(LINE="$line" CONFIRM="$confirm" PROJ="$proj" SE="$se" bun -e 'const s={project:process.env.PROJ,session:process.env.SE,kind:"cmd",line:process.env.LINE};if(process.env.CONFIRM)s.confirm=process.env.CONFIRM;console.log(JSON.stringify([s]))')
  tool "$root" "$h" "$pr" "$step" 2>&1 | tail -1 | bun -e 'const t=await Bun.stdin.text();try{const j=JSON.parse(t);for(const [k,v] of Object.entries(j)){if(k==="label"||k==="atMs")continue;console.log(k+": "+(typeof v==="string"?v:JSON.stringify(v)))}}catch{console.log(t)}'
  echo "count: $(count "$root" "$proj")"; }
# --- seat h422's own additions ---
CLI=$REPO/packages/cli/dist/index.js
# projects <root> [--json]: the operator's command from a shell with that data home; prints both streams and the status
projects() { local root=$1; shift; local out rc; out=$(run "$root" node "$CLI" projects "$@" 2>"$S/.perr"); rc=$?; echo "$out"; [ -s "$S/.perr" ] && echo "stderr: $(cat $S/.perr)"; echo "status: $rc"; }
# pline <root> <project>: the one line of `eidnara projects` that names the project's path
pline() { run "$1" node "$CLI" projects 2>&1 | grep -F -- "$2  directory" || echo "(no line names $2)"; }
# three <root> <project> <harness>: the three counts side by side: the operator's line, workspace show, the harness's list head
three() { local root=$1 proj=$2 h=${3:-pi}
  echo "projects: $(pline "$root" "$proj")"
  echo "workspace show: $(count "$root" "$proj")"
  echo "list: $(tool "$root" "$h" - "[{\"project\":\"$proj\",\"session\":\"ses-count\",\"kind\":\"cmd\",\"line\":\"list\"}]" 2>&1 | tail -1 | cut -c1-400)"; }
# up0 <root>: the fixture daemon on a root with nothing seeded; waits for the ready line and for the operator's command to answer
up0() {
  local root=$1; mkdir -p -m 700 "$root" "$S/home" "$S/cfg"
  ( cd "$S" && exec env -i PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/cfg XDG_DATA_HOME="$root" "$FIXTURE" --state-root "$root" >> "$root.out" 2>> "$root.err" ) & echo $! > "$root.pid"
  for i in $(seq 1 600); do grep -q "\"status\":\"ready\"" "$root.out" 2>/dev/null && break; sleep 0.1; done
  grep -q '"status":"ready"' "$root.out" || { echo "daemon not ready"; return 1; }
  for i in $(seq 1 600); do run "$root" node "$CLI" projects >/dev/null 2>&1 && return 0; sleep 0.1; done
  echo "the operator's command did not answer"; return 1
}
