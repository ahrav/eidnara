#!/bin/bash
# Seat h321: the refused link taken away again. bash cure.sh <person>
# The link at ~/.local/share/eidnara (the place "eidnara"), a look (mini.ts, tag off: a rule typed while Eidnara is off),
# then the directory moved back to its place, and a second look (tag back): what of the time between is there.
S=/data/tsw/tmp/h321.B1pic7
p=$1
bash /home/tsw/research/outside/rig/restore.sh "$p" || exit 7
source /home/tsw/research/outside/rig/env.sh "$p" || exit 9
D=$S/d2/$p
out=$S/out/place-$p-cure.txt
{
echo "== the link at eidnara, person $p, $(date -u +%T)"
mv "$HOME/.local/share/eidnara" "$D/eidnara" && ln -s "$D/eidnara" "$HOME/.local/share/eidnara"
ls -ld "$HOME/.local/share/eidnara" | cut -d' ' -f9-
} > "$out" 2>&1
cd /home/tsw/research/outside/rig && timeout 600 bun mini.ts "$p" off > "$S/out/mini-run-$p-off.log" 2>&1
{
echo "== the cure, $(date -u +%T): the link away, the directory back"
rm "$HOME/.local/share/eidnara" && mv "$D/eidnara" "$HOME/.local/share/eidnara"; echo "exit $?"
ls -ld "$HOME/.local/share/eidnara" | cut -c1-80
} >> "$out" 2>&1
cd /home/tsw/research/outside/rig && timeout 600 bun mini.ts "$p" back > "$S/out/mini-run-$p-back.log" 2>&1
cat "$out"
echo "CURE-DONE $p $(date -u +%T)"
