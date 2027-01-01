# The shell of one person of seat h573: source env.sh <person>. One HOME a person, no XDG variable set (the documents' default places),
# the README's PATH export for the install directory, Node.js line 24 first, Pi 1.10.0 from an npm prefix of the seat's own.
S=/data/tsw/tmp/h573.Gg9KuU
person=$1
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE)'); do unset "$v"; done
case "$person" in p1) port=19731;; p2) port=19732;; p3) port=19733;; p4) port=19734;; p5) port=19735;; p6) port=19736;; p7) port=19737;; o1) port=19741;; *) echo "no such person: $person" >&2; return 9;; esac
export HOME=$S/$person
export PATH=/opt/node/line-24/bin:$S/inst/node_modules/.bin:$S/g/bin:/usr/local/bin:/usr/bin:/bin
export TERM=xterm-256color
export LANG=C.UTF-8
export TMPDIR=$S/t/$person
mkdir -p "$HOME" "$TMPDIR"
# The person's provider: Amazon Bedrock by keys of no account, through the proxy that answers as Bedrock (the seat's scripted model).
export AWS_ACCESS_KEY_ID=AKIDH573SCRIPTEDONLY
export AWS_SECRET_ACCESS_KEY=h573/scripted+only/secret
export AWS_REGION=us-east-1
export HTTPS_PROXY=http://127.0.0.1:$port
export NODE_EXTRA_CA_CERTS=$S/peer-$person/cert.pem
HOST=$S/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
