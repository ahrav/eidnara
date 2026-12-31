#!/bin/bash
# Seat h425: one headless turn in one harness: ask.sh <harness> <checkout> <cell name> "<prompt>"
# The harness has the README's launch for alpha registered in its own way; the cell's screen goes to out/<cell>.txt,
# the scripted model's request log to out/<cell>-peer.jsonl, and the last Read is checked.
S=/data/tsw/tmp/h425.NqDb
h=$1; dir=$2; name=$3; P=$4
case $h in
  codex) source $S/rig/person-env.sh p1; export PEER_KEY=h425-scripted-only; run() { codex exec "$P"; }; show="codex exec \"$P\"" ;;
  gemini) source $S/rig/person-env.sh p1; export GEMINI_API_KEY=h425-scripted-only GOOGLE_GEMINI_BASE_URL=http://127.0.0.1:18425 GEMINI_CLI_TRUST_WORKSPACE=true; run() { gemini --allowed-mcp-server-names eidnara -p "$P"; }; show="GEMINI_CLI_TRUST_WORKSPACE=true gemini --allowed-mcp-server-names eidnara -p \"$P\"" ;;
  opencode) source $S/rig/person-env.sh p1; export PATH=$PATH:/home/tsw/.local/bin; run() { opencode run "$P"; }; show="opencode run \"$P\"" ;;
  qwen) source $S/rig/person-env.sh hs-qwen; export PATH=$S/g/qwen/bin:$PATH; run() { qwen --auth-type openai --openai-api-key h425-scripted-only --openai-base-url http://127.0.0.1:18425/v1 -m scripted -p "$P" --allowed-tools mcp__eidnara__memory_find,mcp__eidnara__memory_read; }; show="qwen … -p \"$P\" --allowed-tools mcp__eidnara__memory_find,mcp__eidnara__memory_read" ;;
  claude) source $S/rig/person-env.sh hs-claude; export PATH=$S/g/claude/bin:$PATH ANTHROPIC_BASE_URL=http://127.0.0.1:18425 ANTHROPIC_API_KEY=h425-scripted-only CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 DISABLE_TELEMETRY=1; run() { claude -p "$P" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read"; }; show="claude -p \"$P\" --allowedTools \"mcp__eidnara__memory_find,mcp__eidnara__memory_read\"" ;;
esac
cd $S/w/$dir || exit 1
: > $S/out/peer.jsonl
{ echo "\$ (in $dir) $show"; timeout 150 bash -c "$(declare -f run); P=\"\$1\"; run" _ "$P" 2>&1 < /dev/null | sed 's/\x1b\[[0-9;]*m//g' | grep -v '^$' | grep -v -E '^(OpenAI Codex|--------|workdir|model|provider|approval|sandbox|reasoning|session id|user|WARNING|- To|Reading|tokens used|[0-9,]+$|warning: Model metadata)' | cut -c1-300 | tail -8; } > $S/out/$name.txt 2>&1
cp $S/out/peer.jsonl $S/out/$name-peer.jsonl
PATH=/usr/bin:/bin bun $S/rig/read-check.ts $S/out/$name-peer.jsonl | tee -a $S/out/$name.txt
