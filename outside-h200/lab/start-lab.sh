#!/bin/bash
# start-lab.sh NAME ROOT [DAEMON_CONFIG_JSON]: starts the lab NAME behind the seat's proxy, from the tip tree's e2e package, on the data root <S>/ROOT/d
S=/data/tsw/tmp/h200.zrbA2t
name=$1; root=$2
L=$S/lab-$name
mkdir -p "$L/in" "$L/out"
. /home/tsw/research/outside/proxy/env.sh
mkdir -p $S/t-$root; [ "$root" != r2 ] && export TMPDIR=$S/t-$root
cd "$S/src/packages/e2e-tests" && H200_S=$S H200_LAB=$L H200_ROOT=$root H200_DAEMON_CONFIG="$3" H200_MODEL_LOG=$S/model-requests-$name.jsonl H200_FIXTURE=$S/target/debug/examples/direct_host_fixture nohup bun /home/tsw/research/outside/lab/src/lab.ts > "$L/lab.log" 2>&1 &
echo $! > "$L/lab.pid"
echo "lab $name pid $(cat "$L/lab.pid")"
