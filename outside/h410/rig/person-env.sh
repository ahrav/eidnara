# The person's shell of seat h410 (after seat h229's): source person-env.sh <cell> <harness dirs, colon-joined> [proxy port]
# One HOME and one data root a cell, the README's PATH export, node line 24 first, nothing of the seat's own session.
S=/data/tsw/tmp/h410.rwXr
_cell=$1; _bins=$2; _port=${3:-18410}
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE)'); do unset "$v"; done
export HOME=$S/h/$_cell
export PATH=/opt/node/line-24/bin:$S/i/node_modules/.bin:$_bins:/usr/local/bin:/usr/bin:/bin
export TERM=xterm-256color
export LANG=C.UTF-8
export TMPDIR=$S/t/$_cell
export XDG_DATA_HOME=$S/d/$_cell
mkdir -p $HOME $TMPDIR; mkdir -p -m 700 $XDG_DATA_HOME
# The person's provider: Amazon Bedrock by keys of no account, through the proxy that answers as Bedrock.
export AWS_ACCESS_KEY_ID=AKIDH410SCRIPTEDONLY
export AWS_SECRET_ACCESS_KEY=h410/scripted+only/secret
export AWS_REGION=us-east-1
export HTTPS_PROXY=http://127.0.0.1:$_port
export NODE_EXTRA_CA_CERTS=$S/peer/cert.pem
