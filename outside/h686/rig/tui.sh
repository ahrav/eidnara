#!/bin/bash
# Seat h686: Pi's own terminal in one cell, with a data root of its own. Usage: tui.sh <config cell> <pi dir> <port> <node bin dir> <tui cell>
S=/data/tsw/tmp/h686.6ZSzto
source $S/rig/cellenv.sh "$1" "$S/harness/$2/node_modules/.bin" "$4" "$3"
export XDG_DATA_HOME=$S/d/$5
export TMPDIR=$S/t/$5
mkdir -p "$TMPDIR"; mkdir -p -m 700 "$XDG_DATA_HOME"
mkdir -p $S/w/$5/repo && cd $S/w/$5/repo || exit 9
[ -d .git ] || { git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h686 -c user.email=h686@example.invalid commit -qm first; }
echo "$5" > $S/peer-$1/cell
/usr/bin/bun $S/rig/tty2.ts 70000 $S/rig/steps-tui.json -- pi --model amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0 > $S/logs/tui-$5.txt 2>&1
eidnara daemon stop > $S/logs/tui-$5-stop.txt 2>&1
echo "TUI-DONE $5"
