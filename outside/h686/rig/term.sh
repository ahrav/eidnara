#!/bin/bash
# Seat h686: a harness's own terminal in a cell of its own data root. Usage: term.sh <config cell> <harness dir> <port> <node bin dir> <term cell> <steps.json> <timeout ms> -- <command...>
S=/data/tsw/tmp/h686.6ZSzto
cfg=$1; hdir=$2; port=$3; nbin=$4; cell=$5; steps=$6; limit=$7; shift 8
source $S/rig/cellenv.sh "$cfg" "$S/harness/$hdir/node_modules/.bin" "$nbin" "$port"
export XDG_DATA_HOME=$S/d/$cell
export TMPDIR=$S/t/$cell
mkdir -p "$TMPDIR"; mkdir -p -m 700 "$XDG_DATA_HOME"
mkdir -p $S/w/$cell/repo && cd $S/w/$cell/repo || exit 9
[ -d .git ] || { git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h686 -c user.email=h686@example.invalid commit -qm first; }
$S/rig/peer-up.sh "$cell" "$port" > /dev/null
echo "$cell" > $S/peer-$cell/cell
/usr/bin/bun $S/rig/tty3.ts "$limit" "$steps" $S/logs/term-$cell.raw.txt -- "$@" > $S/logs/term-$cell.txt 2>&1
eidnara daemon status > $S/logs/term-$cell-daemon.txt 2>&1
eidnara daemon stop >> $S/logs/term-$cell-daemon.txt 2>&1
echo "TERM-DONE $cell"
