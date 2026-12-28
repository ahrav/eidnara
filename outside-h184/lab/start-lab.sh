#!/bin/bash
# start-lab.sh NAME REPO: starts the lab of the tree REPO behind the seat's proxy, from the tree's e2e package
S=$(cat /home/tsw/h184-scratch-path)
name=$1; repo=$2
L=$S/lab-$name
. /home/tsw/research/outside/proxy/env.sh
cd "$repo/packages/e2e-tests" && H184_S=$S H184_LAB=$L nohup bun "$L/lab.ts" > "$L/lab.log" 2>&1 &
echo $! > "$L/lab.pid"
