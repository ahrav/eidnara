# The environment of every process that seat h374 starts: a HOME, a configuration directory and a data root of its own.
S=/data/tsw/tmp/h374.zWOxLu
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE|GOAL|TSW)'); do unset "$v"; done
export HOME=$S/h
export XDG_CONFIG_HOME=$S/h/.config
export XDG_DATA_HOME=$S/d
export TMPDIR=$S/t
export PATH=/opt/node/line-24/bin:$S/i/node_modules/.bin:$S/cc/node_modules/.bin:/usr/local/bin:/usr/bin:/bin
export LANG=C.UTF-8
export TERM=xterm-256color
HOSTBIN=$S/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
