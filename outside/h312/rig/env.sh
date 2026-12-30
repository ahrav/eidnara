# The shell of one person of seat h312 (after seat h303's env.sh): source env.sh <person>. One HOME a person, no XDG variable set
# (the documents' default places), the README's PATH export for the install directory, Node.js line 24 first,
# Pi 1.12.0 and OpenCode 1.19.6 from one npm prefix.
S=/data/tsw/tmp/h312.uuFAAx
person=$1
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE)'); do unset "$v"; done
case "$person" in p1) port=18931;; p2) port=18932;; p3) port=18933;; o1) port=18941;; o2) port=18942;; o3) port=18943;; *) echo "no such person: $person" >&2; return 9;; esac
export HOME=$S/$person
export PATH=/opt/node/line-24/bin:$HOME/eidnara-install/node_modules/.bin:$S/g/bin:/usr/local/bin:/usr/bin:/bin
export TERM=xterm-256color
export LANG=C.UTF-8
export TMPDIR=$S/t/$person
mkdir -p "$HOME" "$TMPDIR"
# The person's provider: Amazon Bedrock by keys of no account, through the proxy that answers as Bedrock.
export AWS_ACCESS_KEY_ID=AKIDH312SCRIPTEDONLY
export AWS_SECRET_ACCESS_KEY=h312/scripted+only/secret
export AWS_REGION=us-east-1
export HTTPS_PROXY=http://127.0.0.1:$port
export NODE_EXTRA_CA_CERTS=$S/peer-$person/cert.pem
