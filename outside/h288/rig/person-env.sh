# The person's shell of seat h288: one HOME of its own, node line 24 first, the README's PATH export for the install
# directory named in $INSTALL (i-rel or i-tip), the provider keys of no account behind the scripted peer.
S=/data/tsw/tmp/h288.RugW
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_)'); do unset "$v"; done
export HOME=$S/h
export INSTALL=${INSTALL:-i-rel}
export PATH=/opt/node/line-24/bin:$S/$INSTALL/node_modules/.bin:$S/h/g/bin:/usr/local/bin:/usr/bin:/bin
export npm_config_prefix=$S/h/g
export TERM=xterm-256color
export LANG=C.UTF-8
export AWS_ACCESS_KEY_ID=AKIDH288SCRIPTEDONLY
export AWS_SECRET_ACCESS_KEY=h288/scripted+only/secret
export AWS_REGION=us-east-1
export HTTPS_PROXY=http://127.0.0.1:18288
export NODE_EXTRA_CA_CERTS=$S/peer/cert.pem
export TMPDIR=$S/t
