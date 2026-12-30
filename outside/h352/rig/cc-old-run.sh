#!/bin/bash
# One headless run of an older Claude Code against the server that is no product code (seat h352):
#   bash cc-old-run.sh <cell> <instructions chars>
# The client is the one installed under cc-old, with a home of its own so that the newer client's files stay apart.
source /data/tsw/tmp/h352.c4lbc3/rig/claude-env.sh
export HOME=$S/h-old
export PATH=$S/cc-old/node_modules/.bin:/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin
cell=$1; n=$2
mkdir -p $HOME $S/stubproj-old && cd $S/stubproj-old && git init -q . 2>/dev/null
timeout 60 claude mcp remove stub -s local > /dev/null 2>&1
timeout 60 claude mcp add stub --scope local --env STUB_INSTR=$n --env STUB_DESC=6000 -- /usr/bin/bun $S/rig/stub-mcp.ts > /dev/null 2>&1
echo "$cell" > $S/peer/cell
CLAUDE_CODE_MCP_STARTUP_WAIT_MS=20000 timeout 120 claude -p "Hello." --allowedTools "mcp__stub__stub_echo" < /dev/null > $S/out/cc/$cell.out 2> $S/out/cc/$cell.err
echo "exit=$? $(head -c 200 $S/out/cc/$cell.out) $(head -c 300 $S/out/cc/$cell.err)"
