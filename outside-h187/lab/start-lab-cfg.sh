#!/bin/bash
# start-lab.sh NAME ROOT: starts the lab NAME of the tip's tree behind the seat's proxy, from the tree's e2e package, on the data root <S>/ROOT/d
S=/data/tsw/tmp/h187.vKv03H
name=$1; root=$2
L=$S/lab-$name
. /home/tsw/research/outside/proxy/env.sh
cd "$S/tip/packages/e2e-tests" && H187_S=$S H187_LAB=$L H187_ROOT=$root H187_DAEMON_CONFIG="$3" H187_FIXTURE=$S/target/debug/examples/direct_host_fixture nohup bun "$L/lab.ts" > "$L/lab.log" 2>&1 &
echo $! > "$L/lab.pid"
