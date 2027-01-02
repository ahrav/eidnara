#!/bin/bash
# Seat h686: the README's three commands for Pi in one cell. Usage: setup-pi.sh <cell> <pi version dir> <port> <node bin dir> <steps.json>
S=/data/tsw/tmp/h686.6ZSzto
cell=$1; hbin=$S/harness/$2/node_modules/.bin; port=$3; nbin=$4; steps=$5
source $S/rig/cellenv.sh "$cell" "$hbin" "$nbin" "$port"
cd "$HOME" || exit 9
{
  echo "### $(date -u +%T) cell $cell: $(which pi) $(pi --version 2>&1 | head -1); node $(node --version)"
  echo "### pi install $S/i/node_modules/@eidnara/pi"
  pi install "$S/i/node_modules/@eidnara/pi" 2>&1
  echo "### exit $?"
  echo "### eidnara doctor --harness pi --force"
  eidnara doctor --harness pi --force 2>&1 | sed 's/\x1b\[[0-9;?]*[A-Za-z]//g'
  echo "### exit ${PIPESTATUS[0]}"
} > $S/logs/install-$cell.txt 2>&1
/usr/bin/bun $S/rig/tty.ts 120000 "$steps" -- eidnara setup --harness pi > $S/logs/setup-$cell.txt 2>&1
echo "SETUP-DONE $cell"
