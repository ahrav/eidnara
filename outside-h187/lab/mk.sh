#!/bin/bash
# mk.sh NAME: renders the lab sources of seat h187 for the tip's tree into <S>/lab-NAME (lib.ts, lab.ts, steps/)
S=/data/tsw/tmp/h187.vKv03H
name=$1; repo=$S/tip
L=$S/lab-$name
mkdir -p "$L/steps" "$L/in" "$L/out"
for f in lib.ts lab.ts plan.ts oc.ts; do sed -e "s|@REPO@|$repo|g" -e "s|@LAB@|$L|g" /home/tsw/research/outside/lab/src/$f > "$L/$f"; done
for f in /home/tsw/research/outside/lab/steps/*.ts; do sed -e "s|@REPO@|$repo|g" -e "s|@LAB@|$L|g" "$f" > "$L/steps/$(basename "$f")"; done
echo "$L"
