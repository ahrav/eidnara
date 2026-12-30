#!/bin/bash
# Seat h321: a refused link below the data home taken away again. bash cure2.sh <person> <place below the data home> <tag>
# A look with the link (mini.ts, tag <tag>off: a rule typed meanwhile), the directory moved back, a second look (<tag>back).
S=/data/tsw/tmp/h321.B1pic7
p=$1; rel=$2; tag=$3; name=$(basename "$rel")
bash /home/tsw/research/outside/rig/restore.sh "$p" || exit 7
source /home/tsw/research/outside/rig/env.sh "$p" || exit 9
D=$S/d2/$p
out=$S/out/place-$p-cure-$tag.txt
{
echo "== the link at $rel, person $p, $(date -u +%T)"
mv "$HOME/.local/share/$rel" "$D/$name" && ln -s "$D/$name" "$HOME/.local/share/$rel"
ls -ld "$HOME/.local/share/$rel" | cut -d' ' -f9-
} > "$out" 2>&1
cd /home/tsw/research/outside/rig && timeout 600 bun mini.ts "$p" "${tag}off" > "$S/out/mini-run-$p-${tag}off.log" 2>&1
{
echo "== the cure, $(date -u +%T): the link away, the directory back"
rm "$HOME/.local/share/$rel" && mv "$D/$name" "$HOME/.local/share/$rel"; echo "exit $?"
} >> "$out" 2>&1
cd /home/tsw/research/outside/rig && timeout 600 bun mini.ts "$p" "${tag}back" > "$S/out/mini-run-$p-${tag}back.log" 2>&1
cat "$out"
echo "CURE-DONE $p $rel $(date -u +%T)"
