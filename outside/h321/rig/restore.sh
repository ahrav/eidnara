#!/bin/bash
# Seat h321: puts the person's state behind the day back, real directories in every place. bash restore.sh <person>
S=/data/tsw/tmp/h321.B1pic7
p=$1
source /home/tsw/research/outside/rig/env.sh "$p" || exit 9
H=$S/$p
# a HOME that is a link, from the place "home": the link goes, and what stood behind it comes back as the real directory
if [ -L "$H" ]; then t=$(readlink "$H"); rm "$H"; mv "$t" "$H"; fi
[ -x "$H/eidnara-install/node_modules/.bin/eidnara" ] && (cd "$H" && timeout 60 eidnara daemon stop > /dev/null 2>&1)
pkill -u "$(id -u)" -f "$H/.local/share/eidnara/lifecycle/generations" 2>/dev/null
pkill -u "$(id -u)" -f "$S/d2/$p/" 2>/dev/null
sleep 1
for d in .config .local .pi .bun .cache work eidnara-install; do rm -rf "$H/$d"; done
rm -rf "$S/t/$p" "$S/d2/$p" "$H/context-copy"
for d in .config .local .pi .bun .cache work eidnara-install; do [ -e "$S/snap/$p/home/$d" ] && cp -a "$S/snap/$p/home/$d" "$H/"; done
cp -a "$S/snap/$p/tmp" "$S/t/$p"
mkdir -p -m 700 "$S/d2/$p"
echo "RESTORED $p $(date -u +%T)"
