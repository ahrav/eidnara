#!/bin/bash
# start-lab.sh NAME ROOT [DAEMON_CONFIG_JSON] [USER_EXTRA_JSON]: starts the lab NAME behind the seat's proxy, from the tip tree's e2e package, on the data root <S>/ROOT/d
S=/data/tsw/tmp/h232.s3sLaR
name=$1; root=$2
L=$S/lab-$name
mkdir -p "$L/in" "$L/out" "$S/t-$root"
. /home/tsw/research/outside/proxy/env.sh
export TMPDIR=$S/t-$root
MANIFEST=/data/tsw/checkout/packages/host-linux-x64-gnu/payload-manifest.json; [ -n "$H232_NO_SEARCH" ] && MANIFEST=
cd /data/tsw/checkout/packages/e2e-tests && H232_S=$S H232_LAB=$L H232_ROOT=$root H232_DAEMON_CONFIG="$3" H232_USER_EXTRA="$4" H232_PA=$S/proj H232_MODEL_LOG=$S/model-requests-$name.jsonl H232_SEARCH_MANIFEST=$MANIFEST H232_FIXTURE=/data/tsw/checkout/target/release/examples/direct_host_fixture nohup bun /home/tsw/research/outside/lab/src/lab.ts > "$L/lab.log" 2>&1 &
echo $! > "$L/lab.pid"
echo "lab $name pid $(cat "$L/lab.pid")"
