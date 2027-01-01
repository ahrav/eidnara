# The person's shell for the tool-only house behind a real model (seat h509, after h460's): Claude Code 2.1.358 on
# Amazon Bedrock through the worker's own profile (the profile's file is named, never read by the seat).
# Wants: lane (h or s) and CC_MODEL set by the caller.
S=/data/tsw/tmp/h509.sBC2w0
for v in $(env | cut -d= -f1 | grep -E '^(PI_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE|GOAL|TSW|HTTPS_PROXY)'); do unset "$v"; done
export AWS_CONFIG_FILE=/home/tsw/.aws/config
export HOME=$S/h
export PATH=/opt/node/line-24/bin:$S/i/node_modules/.bin:$S/h/g/bin:/usr/local/bin:/usr/bin:/bin
export TERM=xterm-256color
export LANG=C.UTF-8
export TMPDIR=$S/t
export XDG_DATA_HOME=$S/d/real
export CLAUDE_CONFIG_DIR=$S/ccconf/$lane
export CLAUDE_CODE_USE_BEDROCK=1
export ANTHROPIC_MODEL=$CC_MODEL
export ANTHROPIC_SMALL_FAST_MODEL=global.anthropic.claude-haiku-5-5
export DISABLE_AUTOUPDATER=1 DISABLE_TELEMETRY=1 DISABLE_ERROR_REPORTING=1 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1
