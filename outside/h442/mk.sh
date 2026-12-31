#!/bin/bash
# Outside seat h442: turn the worktree's present edit into one defect's patch file and restore the tree.
# usage: mk.sh <name>
set -e
S=$(cat ~/research/outside/h442-scratch-path.txt)
cd "$S/wt"
git diff > "$S/work/defects/$1.patch"
git checkout -q -- .
wc -l "$S/work/defects/$1.patch"
grep -c '^[-+][^-+]' "$S/work/defects/$1.patch"
