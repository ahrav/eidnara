# The person's shell of seat h425 (after seat h410's): source person-env.sh <person>
# One HOME and one data root a person, the README's PATH export, node line 24 first, nothing of the seat's own session.
S=/data/tsw/tmp/h425.NqDb
_p=$1
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|GOOGLE_|CODEX_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE)'); do unset "$v"; done
export HOME=$S/h/$_p
export PATH=/opt/node/line-24/bin:$S/i/node_modules/.bin:$S/g/codex/bin:$S/g/gemini/bin:/usr/local/bin:/usr/bin:/bin
export TERM=xterm-256color
export LANG=C.UTF-8
export TMPDIR=$S/t/$_p
export XDG_DATA_HOME=$S/d/$_p
mkdir -p $HOME $TMPDIR; mkdir -p -m 700 $XDG_DATA_HOME
EH=$S/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
