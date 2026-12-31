# The person's shell of seat h460: one HOME of its own, the README's PATH export, node line 24 first.
# The provider is real: Amazon Bedrock through the worker's own profile (the profile's file is named, never read by the seat).
S=/data/tsw/tmp/h460.7n0T02
for v in $(env | cut -d= -f1 | grep -E '^(PI_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE|GOAL|TSW)'); do unset "$v"; done
export AWS_CONFIG_FILE=/home/tsw/.aws/config
export HOME=$S/h
export PATH=$S/nopy:/opt/node/line-24/bin:$S/inst/node_modules/.bin:$S/h/g/bin:/usr/local/bin:/usr/bin:/bin
export npm_config_prefix=$S/h/g
export TERM=xterm-256color
export LANG=C.UTF-8
export TMPDIR=$S/t
export XDG_DATA_HOME=$S/d
