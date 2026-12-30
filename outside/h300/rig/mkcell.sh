#!/bin/bash
# A cell of seat h300: a home copied from the base home, a data root of its own, and a small repository as the project.
S=/data/tsw/tmp/h300.w8J3W5
cell=$1
rm -rf "$S/hl-$cell" "$S/d/$cell" "$S/w/$cell"
mkdir -p "$S/hl-$cell" "$S/d/$cell" "$S/w/$cell/repo"; chmod 700 "$S/d/$cell"
cp -a "$S/hl-base/.config" "$S/hl-base/.pi" "$S/hl-$cell/"
cd "$S/w/$cell/repo" && git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h300 -c user.email=h300@example.invalid commit -qm first
echo "$S/w/$cell/repo"
