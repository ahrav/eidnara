# The person's shell of seat h509: one HOME, the README's PATH export, node line 24 first. Sourced by each command of the walk.
S=/data/tsw/tmp/h509.sBC2w0
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE|GOAL|TSW)'); do unset "$v"; done
export HOME=$S/h
export PATH=/opt/node/line-24/bin:$S/i/node_modules/.bin:$S/h/g/bin:/usr/local/bin:/usr/bin:/bin
export npm_config_prefix=$S/h/g
export TERM=xterm-256color
export LANG=C.UTF-8
export TMPDIR=$S/t
export XDG_DATA_HOME=$S/d/base
# The person's provider: Amazon Bedrock by keys of no account, through the proxy that answers as Bedrock.
export AWS_ACCESS_KEY_ID=AKIDH509SCRIPTEDONLY
export AWS_SECRET_ACCESS_KEY=h509/scripted+only/secret
export AWS_REGION=us-east-1
export HTTPS_PROXY=http://127.0.0.1:18509
export NODE_EXTRA_CA_CERTS=$S/peer-a/cert.pem
