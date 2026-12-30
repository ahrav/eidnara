#!/bin/bash
# Seat h321: an installed search admission behind a link, in a session. bash adm.sh <person>
# The person's state behind the day; the admission's two records (made by the repository's example) installed by the product's
# command; a short look (mini.ts, tag adm); then search-admission moved and a link left; a second look (tag admlink).
S=/data/tsw/tmp/h321.B1pic7
p=$1
bash /home/tsw/research/outside/rig/restore.sh "$p" || exit 7
source /home/tsw/research/outside/rig/env.sh "$p" || exit 9
D=$S/d2/$p
HB=$HOME/eidnara-install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
out=$S/out/place-$p-adm.txt
{
echo "== the admission installed, person $p, $(date -u +%T)"
"$HB" install-search-admission "$S/adm/runtime-manifest.json" "$S/adm/campaign-evidence.json"; echo "exit $?"
ls "$HOME/.local/share/search-admission"
} > "$out" 2>&1
cd /home/tsw/research/outside/rig && timeout 600 bun mini.ts "$p" adm > "$S/out/mini-run-$p-adm.log" 2>&1
{
cd "$HOME"; eidnara daemon start | head -n 1; sleep 20
echo "== search status with the admission, $(date -u +%T)"; (cd "$HOME/work/shop" && "$HB" search status 2>&1 | cut -c1-300); eidnara daemon stop | head -n 1
echo "== search-admission moved and a link left"
mv "$HOME/.local/share/search-admission" "$D/search-admission" && ln -s "$D/search-admission" "$HOME/.local/share/search-admission"; ls -ld "$HOME/.local/share/search-admission" | cut -d' ' -f9-
} >> "$out" 2>&1
cd /home/tsw/research/outside/rig && timeout 600 bun mini.ts "$p" admlink > "$S/out/mini-run-$p-admlink.log" 2>&1
{
cd "$HOME"; eidnara daemon start | head -n 1; sleep 5
echo "== search status behind the link, $(date -u +%T)"; (cd "$HOME/work/shop" && "$HB" search status 2>&1 | cut -c1-300); eidnara daemon stop | head -n 1
} >> "$out" 2>&1
cat "$out"
echo "ADM-DONE $p $(date -u +%T)"
