# Seat h484: the environment of Gemini CLI 0.74.1 as a plain host of the tool server: a HOME of its own and the
# scripted model of seat h425 (outside/h425/rig/peer.ts on its branch) on this host. After seat h425's rig.
S=/data/tsw/tmp/h484.vQjcgy
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|GOOGLE_|CODEX_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE|GOAL|TSW)'); do unset "$v"; done
export HOME=$S/h-gm TMPDIR=$S/t LANG=C.UTF-8 TERM=xterm-256color
export PATH=/opt/node/line-24/bin:$S/g/gemini/bin:$S/g/codex/bin:/usr/local/bin:/usr/bin:/bin
export GEMINI_API_KEY=h484-scripted-only GOOGLE_GEMINI_BASE_URL=http://127.0.0.1:18485 GEMINI_CLI_TRUST_WORKSPACE=true
