# env.sh: the environment of every process that seat h507 starts. A home, a configuration directory and a data root
# of the seat's own under its scratch; the install directory is the one the README's Install block gives.
S=/data/tsw/tmp/h507.J4b8k6
I=$S/install
HOSTBIN=$I/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
# run <command...>: the command as the person's terminal would start it (PATH as Install says, Node 24 first)
run() { env -i PATH=$I/node_modules/.bin:/opt/node/line-24/bin:/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/cfg XDG_DATA_HOME=$S/data TERM=dumb "$@"; }
# mcp '<bind>' '<calls>' [launch arguments...]: one server of the tool mode and a list of calls, by the seat's client
mcp() { run bun /home/tsw/research/outside/rig/mcp.ts "$HOSTBIN" "$@"; }
# cnt <workspace> [directory]: the workspace's count as the operator's command prints it
cnt() { if [ -n "$2" ]; then run "$HOSTBIN" workspace show --workspace "$1" --directory "$2" 2>/dev/null | head -1; else run "$HOSTBIN" workspace show --workspace "$1" 2>/dev/null | head -1; fi; }
# cell <label> '<bind>' '<calls>': prints the label, the launch, the client's lines and the count behind
cell() { echo "## $1"; echo "launch: eidnara-host gateway --tools '$2'"; mcp "$2" "$3"; echo "count behind (workspace show --workspace ${4:-ws-1}): $(cnt ${4:-ws-1} $5)"; echo; }
B1='{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read","write"]}'
# tool <harness: pi|opencode> <principal or -> '<steps json>': the plugins' own tool bodies and the person's mark, list
# and show commands over the plugins' kernel client, against the installed daemon that `eidnara daemon start` started
tool() { run bun /home/tsw/research/outside/rig/tool.ts "$S/data/eidnara/run/connection.json" "$@"; }
P=$S/proj
BP='{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read","write"],"directory":"/data/tsw/tmp/h507.J4b8k6/proj","existing_project":true}'
# The person's shell for Claude Code 2.1.358 (installed from npm under the seat's home), pointed at the scripted model.
CCP=$S/ccproj
cc() { env -i PATH=$S/home/g/bin:$I/node_modules/.bin:/opt/node/line-24/bin:/usr/bin:/bin HOME=$S/home TERM=dumb ANTHROPIC_BASE_URL=http://127.0.0.1:18507 ANTHROPIC_API_KEY=h507-scripted-only-key-of-no-account DISABLE_AUTOUPDATER=1 DISABLE_TELEMETRY=1 DISABLE_ERROR_REPORTING=1 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 "$@"; }
# ccrun <cell> <allowed tools> <prompt>: one headless run as the README's line gives it, from the project's root
ccrun() { local cell=$1 allowed=$2 prompt=$3; echo "$cell" > $S/peer/cell; echo "## $cell"; echo "\$ claude -p \"$prompt\" --allowedTools \"$allowed\""; ( cd $CCP && cc timeout 120 claude -p "$prompt" --allowedTools "$allowed" < /dev/null 2>&1 ); echo "status: $?"; }
