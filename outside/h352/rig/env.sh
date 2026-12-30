# The environment of every process that seat h352 starts: a HOME, a configuration directory and a data root of its own.
S=/data/tsw/tmp/h352.c4lbc3
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE|GOAL|TSW)'); do unset "$v"; done
export HOME=$S/h
export XDG_CONFIG_HOME=$S/h/.config
export XDG_DATA_HOME=$S/d
export TMPDIR=$S/t
export PATH=/opt/node/line-24/bin:$S/cc/node_modules/.bin:/usr/local/bin:/usr/bin:/bin
export LANG=C.UTF-8
export TERM=xterm-256color
HOSTBIN=$S/pay/payload/bin/eidnara-host
DIGEST=5369152cb0cc0608dde236bd09970d2fc48acd492de00fbecefa312ed1fc6bae
