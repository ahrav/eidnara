#!/bin/bash
# Seat h484: one headless run of Codex CLI 0.180.0 as a plain host of the tool server: bash cx-run.sh <cell> <prompt>
# Its model is seat h425's scripted one, by a provider table in the home's config.toml. After seat h425's rig.
S=/data/tsw/tmp/h484.vQjcgy
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|GOOGLE_|CODEX_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE|GOAL|TSW)'); do unset "$v"; done
export HOME=$S/h-cx TMPDIR=$S/t LANG=C.UTF-8 TERM=xterm-256color PEER_KEY=h484-scripted-only
export PATH=/opt/node/line-24/bin:$S/g/codex/bin:/usr/local/bin:/usr/bin:/bin
cell=$1; prompt=$2
cd "$S/cxproj" || exit 9
mkdir -p $S/out/cx
if [ "$cell" = register ]; then
  bind='{"request_id":"launch","versions":[1,2],"workspace":"ws-cx","principal":"me","host_session":"tools-cx","sources":["memory"],"operations":["find","read","write"],"directory":"'"$S"'/cxproj","existing_project":true}'
  codex --version
  timeout 60 codex mcp add eidnara --env XDG_DATA_HOME="$S/d2" --env H484_WIRE=wire-cx -- "$S/rig/wired-host.sh" gateway --tools "$bind" 2>&1 | tail -2 | cut -c1-200
  exit 0
fi
for f in in.jsonl out.jsonl err.log; do printf '# cell %s\n' "$cell" >> $S/wire-cx/$f; done
printf '{"cell":"%s"}\n' "$cell" >> $S/peer2/requests.jsonl
echo "== $(date -u +%T) [$cell]: codex exec \"$prompt\""
timeout ${CX_TIMEOUT:-120} codex exec "$prompt" < /dev/null > $S/out/cx/$cell.out 2> $S/out/cx/$cell.err
rc=$?
sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' $S/out/cx/$cell.out | grep -v '^\s*$' | cut -c1-400 | tail -5
sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' $S/out/cx/$cell.err | grep -v '^\s*$' | cut -c1-300 | tail -6
echo "== $(date -u +%T) [$cell] exit $rc"
