#!/bin/bash
# Seat h321: the other disk is not there. bash gone.sh <person>
# The data home is moved and a link is left (the place "datahome"); then the directory behind the link is taken away, as a disk that
# is not mounted leaves it, and the person works on (mini.ts, tag gone); then the disk is back and what was made meanwhile lies
# under it (tag goneback).
S=/data/tsw/tmp/h321.B1pic7
p=$1
bash /home/tsw/research/outside/rig/restore.sh "$p" || exit 7
source /home/tsw/research/outside/rig/env.sh "$p" || exit 9
D=$S/d2/$p
out=$S/out/place-$p-gone.txt
{
echo "== the other disk is not there, person $p, $(date -u +%T)"
mv "$HOME/.local/share" "$D/share" && ln -s "$D/share" "$HOME/.local/share" && mv "$D/share" "$D/share.not-mounted"
ls -ld "$HOME/.local/share" | cut -d' ' -f9-; ls "$D"
} > "$out" 2>&1
cd /home/tsw/research/outside/rig && timeout 600 bun mini.ts "$p" gone > "$S/out/mini-run-$p-gone.log" 2>&1
{
echo "== behind the first look, $(date -u +%T): what stands behind the link"
find "$D" -maxdepth 4 -name 'store.db' -printf '%s bytes %TT %p\n' | cut -c1-160
find "$D/share" -type f | wc -l
echo "== the disk is back: what was made meanwhile is under the mount"
mv "$D/share" "$D/share.made-meanwhile" && mv "$D/share.not-mounted" "$D/share"; ls "$D"
} >> "$out" 2>&1
cd /home/tsw/research/outside/rig && timeout 600 bun mini.ts "$p" goneback > "$S/out/mini-run-$p-goneback.log" 2>&1
find "$D" -maxdepth 4 -name 'store.db' -printf '%s bytes %TT %p\n' | cut -c1-160 >> "$out" 2>&1
cat "$out"
echo "GONE-DONE $p $(date -u +%T)"
