#!/bin/bash
# Seat h484: one headless run of OpenCode 1.19.6 as a host of the tool server, with no plugin of Eidnara's:
#   bash oc-run.sh <cell> <arguments of `opencode run`...>
# Its model is the scripted one, by the provider's address in the directory's opencode.json. After seat h352's rig.
S=/data/tsw/tmp/h484.vQjcgy
for v in $(env | cut -d= -f1 | grep -E '^(PI_|AWS_|ANTHROPIC_|OPENAI_|GEMINI_|OPENCODE_|XDG_|EIDNARA_|BUN_|NODE_|npm_|CLAUDE|GOAL|TSW)'); do unset "$v"; done
export HOME=$S/h-oc XDG_CONFIG_HOME=$S/h-oc/.config XDG_DATA_HOME=$S/ocdata TMPDIR=$S/t LANG=C.UTF-8 TERM=xterm-256color
export PATH=/opt/node/line-24/bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin
cell=$1; shift
echo "$cell" > $S/peer/cell
cd "$S/ocproj" || exit 9
mkdir -p $S/out/oc
for f in in.jsonl out.jsonl err.log; do printf '# cell %s\n' "$cell" >> $S/wire-oc/$f; done
echo "== $(date -u +%T) [$cell]: opencode run $*"
timeout ${OC_TIMEOUT:-120} opencode run "$@" < /dev/null > $S/out/oc/$cell.out 2> $S/out/oc/$cell.err
rc=$?
sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' $S/out/oc/$cell.out | grep -v '^\s*$' | cut -c1-400 | head -8
[ -s $S/out/oc/$cell.err ] && { echo "-- stderr:"; sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' $S/out/oc/$cell.err | grep -v '^\s*$' | cut -c1-400 | head -8; }
echo "== $(date -u +%T) [$cell] exit $rc"
