# Seat h484: the environment of each process of the tool-only house: a HOME, a configuration directory and a data
# root of the seat's own, and Claude Code pointed at the scripted model on this host. After seat h352's rig.
S=/data/tsw/tmp/h484.vQjcgy
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE|GOAL|TSW)'); do unset "$v"; done
export HOME=$S/h
export XDG_CONFIG_HOME=$S/h/.config
export TMPDIR=$S/t
export PATH=/opt/node/line-24/bin:$S/cc/node_modules/.bin:/usr/local/bin:/usr/bin:/bin
export LANG=C.UTF-8
export TERM=xterm-256color
export ANTHROPIC_BASE_URL=http://127.0.0.1:18484
export ANTHROPIC_API_KEY=h484-scripted-only-key-of-no-account
export DISABLE_AUTOUPDATER=1 DISABLE_TELEMETRY=1 DISABLE_ERROR_REPORTING=1 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1
