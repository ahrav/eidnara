# Seat h686: the person's shell of one cell. Usage: source cellenv.sh <cell> <harness bin dir> <node bin dir> <peer port>
# One HOME, one configuration home and one data root a cell; nothing of the seat's own session reaches a harness.
S=/data/tsw/tmp/h686.6ZSzto
H686_CELL=$1
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE|GH_|GITHUB_)'); do unset "$v"; done
export HOME=$S/p/$H686_CELL/h
export XDG_CONFIG_HOME=$S/p/$H686_CELL/c
export XDG_DATA_HOME=$S/d/$H686_CELL
export PATH=$3:$S/i/node_modules/.bin:$2:/usr/local/bin:/usr/bin:/bin
export TERM=xterm-256color
export LANG=C.UTF-8
export TMPDIR=$S/t/$H686_CELL
export AWS_ACCESS_KEY_ID=AKIDH686SCRIPTEDONLY
export AWS_SECRET_ACCESS_KEY=h686/scripted+only/secret
export AWS_REGION=us-east-1
export HTTPS_PROXY=http://127.0.0.1:$4
export NODE_EXTRA_CA_CERTS=$S/peer/cert.pem
mkdir -p "$HOME" "$XDG_CONFIG_HOME" "$TMPDIR"
mkdir -p -m 700 "$XDG_DATA_HOME"
