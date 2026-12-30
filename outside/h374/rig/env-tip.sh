# The environment of the second house of seat h374: a build of the default branch's tip under its own install
# directory, data root, configuration directory and HOME, with Claude Code pointed at the same scripted model.
S=/data/tsw/tmp/h374.zWOxLu
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE|GOAL|TSW|H374_)'); do unset "$v"; done
export HOME=$S/h2
export XDG_CONFIG_HOME=$S/h2/.config
export XDG_DATA_HOME=$S/d2
export TMPDIR=$S/t
export PATH=/opt/node/line-24/bin:$S/i2/node_modules/.bin:$S/cc/node_modules/.bin:/usr/local/bin:/usr/bin:/bin
export LANG=C.UTF-8
export TERM=xterm-256color
HOSTBIN=$S/i2/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
export H374_HOSTBIN=$HOSTBIN
export ANTHROPIC_BASE_URL=http://127.0.0.1:18374
export ANTHROPIC_API_KEY=h374-scripted-only-key-of-no-account
export DISABLE_AUTOUPDATER=1 DISABLE_TELEMETRY=1 DISABLE_ERROR_REPORTING=1 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1
