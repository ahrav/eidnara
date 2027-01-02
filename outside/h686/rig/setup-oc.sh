#!/bin/bash
# Seat h686: the README's commands for OpenCode in one cell. Usage: setup-oc.sh <cell> <oc version dir> <port> <node bin dir> <steps.json>
S=/data/tsw/tmp/h686.6ZSzto
cell=$1; hbin=$S/harness/$2/node_modules/.bin; port=$3; nbin=$4; steps=$5
source $S/rig/cellenv.sh "$cell" "$hbin" "$nbin" "$port"
cd "$HOME" || exit 9
{
  echo "### $(date -u +%T) cell $cell: $(which opencode) $(opencode --version 2>&1 | head -1); node $(node --version)"
  echo "### eidnara doctor --harness opencode (ahead of setup)"
  eidnara doctor --harness opencode 2>&1 | sed 's/\x1b\[[0-9;?]*[A-Za-z]//g'
  echo "### exit ${PIPESTATUS[0]}"
} > $S/logs/install-$cell.txt 2>&1
/usr/bin/bun $S/rig/tty.ts 120000 "$steps" -- eidnara setup --harness opencode > $S/logs/setup-$cell.txt 2>&1
echo "SETUP-DONE $cell"
