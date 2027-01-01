#!/bin/bash
# One person's scripted model and the README's steps behind the install: bash person-setup.sh <person>
# (pi install of the package by its path, eidnara doctor --harness pi --force, eidnara setup --harness pi with a summarizer chosen).
S=/data/tsw/tmp/h573.Gg9KuU
p=$1
bash $S/rig/peer-start.sh "$p" || exit 7
source $S/rig/env.sh "$p" || exit 9
mkdir -p $S/out
cd $S/inst || exit 8
pi install "$PWD/node_modules/@eidnara/pi" 2>&1 | tail -n 1
eidnara doctor --harness pi --force > $S/out/doctor-force-$p.txt 2>&1
timeout 170 /usr/bin/bun $S/rig/tty.ts 150000 $S/rig/pi-steps.json -- eidnara setup --harness pi > $S/out/setup-$p.txt 2>&1
tail -n 3 $S/out/setup-$p.txt
echo "SETUP-DONE $p $(date -u +%T)"
