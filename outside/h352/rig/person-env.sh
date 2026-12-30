# The person's shell of seat h352, after seat h245's: one HOME, the README's PATH export, node line 24 first, and the
# provider as Amazon Bedrock by keys of no account, through the proxy that answers as Bedrock. Sourced by each command.
S=/data/tsw/tmp/h352.c4lbc3
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE|GOAL|TSW)'); do unset "$v"; done
export HOME=$S/h
export PATH=/opt/node/line-24/bin:$S/i/node_modules/.bin:$S/h/g/bin:/usr/local/bin:/usr/bin:/bin
export npm_config_prefix=$S/h/g
export TERM=xterm-256color
export LANG=C.UTF-8
export TMPDIR=$S/t
export XDG_DATA_HOME=$S/d
export AWS_ACCESS_KEY_ID=AKIDH352SCRIPTEDONLY
export AWS_SECRET_ACCESS_KEY=h352/scripted+only/secret
export AWS_REGION=us-east-1
export HTTPS_PROXY=http://127.0.0.1:18353
export NODE_EXTRA_CA_CERTS=$S/peer-a/cert.pem
