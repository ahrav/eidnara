#!/bin/bash
# Seat h321: the person's state behind the day, with the daemon stopped as the README's copy steps ask. bash snap.sh <person>
S=/data/tsw/tmp/h321.B1pic7
source /home/tsw/research/outside/rig/env.sh "$1" || exit 9
cd "$HOME" || exit 8
eidnara daemon stop; echo "stop exit $?"
eidnara daemon status | head -n 2
rm -rf "$S/snap/$1"; mkdir -p "$S/snap/$1/home"
for d in .config .local .pi .bun .cache work eidnara-install; do [ -e "$HOME/$d" ] && cp -a "$HOME/$d" "$S/snap/$1/home/"; done
cp -a "$S/t/$1" "$S/snap/$1/tmp"
du -sh "$S/snap/$1"
echo "SNAP-DONE $1 $(date -u +%T)"
