# The shell of one person of seat h321 (after seat h253's): source env.sh <p|o>. One HOME a person, no XDG variable set,
# the README's PATH export for the install directory, Node.js line 24 first, the harness from the person's own npm prefix ($HOME/g),
# which is also where the harness's own update command puts a new release.
S=/data/tsw/tmp/h321.B1pic7
person=$1
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|NPM_|CLAUDE)'); do unset "$v"; done
case "$person" in p) port=18631;; o) port=18641;; pr) port=18651;; or) port=18661;; x) port=18631;; xr) port=18651;; *) echo "no such person: $person" >&2; return 9;; esac
export HOME=$S/$person
export PATH=/opt/node/line-24/bin:$HOME/eidnara-install/node_modules/.bin:$HOME/g/bin:/usr/local/bin:/usr/bin:/bin
export TERM=xterm-256color
export LANG=C.UTF-8
export TMPDIR=$S/t/$person
export NPM_CONFIG_PREFIX=$HOME/g
mkdir -p "$HOME/g" "$TMPDIR"
# The person's provider: Amazon Bedrock by keys of no account, through the proxy that answers as Bedrock.
export AWS_ACCESS_KEY_ID=AKIDH258SCRIPTEDONLY
export AWS_SECRET_ACCESS_KEY=h321/scripted+only/secret
export AWS_REGION=us-east-1
export HTTPS_PROXY=http://127.0.0.1:$port
export NODE_EXTRA_CA_CERTS=$S/peer-$person/cert.pem
