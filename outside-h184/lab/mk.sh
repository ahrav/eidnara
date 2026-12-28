#!/bin/bash
# mk.sh NAME REPO: renders the lab sources for the tree REPO into <S>/lab-NAME (lib.ts, lab.ts, steps/)
S=$(cat /home/tsw/h184-scratch-path)
name=$1; repo=$2
L=$S/lab-$name
mkdir -p "$L/steps" "$L/in" "$L/out"
for f in lib.ts lab.ts plan.ts oc.ts; do sed -e "s|@REPO@|$repo|g" -e "s|@LAB@|$L|g" /home/tsw/research/outside/lab/src/$f > "$L/$f"; done
for f in /home/tsw/research/outside/lab/steps/*.ts; do sed -e "s|@REPO@|$repo|g" -e "s|@LAB@|$L|g" "$f" > "$L/steps/$(basename "$f")"; done
echo "$L"
