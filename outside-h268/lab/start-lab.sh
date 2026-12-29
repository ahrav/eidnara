#!/bin/bash
# start-lab.sh NAME ROOT [DAEMON_CONFIG_JSON] [USER_EXTRA_JSON]: starts the lab NAME behind the seat's proxy, from the tip tree's e2e package, on the data root <S>/ROOT/d
S=/data/tsw/tmp/h268.CwYOBU
name=$1; root=$2
L=$S/lab-$name
mkdir -p "$L/in" "$L/out" "$S/t-$root"
. /home/tsw/research/outside/h268/proxy/env.sh
export TMPDIR=$S/t-$root
MANIFEST=/data/tsw/checkout/packages/host-linux-x64-gnu/payload-manifest.json; [ -n "$H268_NO_SEARCH" ] && MANIFEST=
cd /data/tsw/checkout/packages/e2e-tests && H268_S=$S H268_LAB=$L H268_ROOT=$root H268_DAEMON_CONFIG="$3" H268_USER_EXTRA="$4" H268_PA=$S/proj H268_PB=$S/projb H268_MODEL_LOG=$S/model-requests-$name.jsonl H268_SEARCH_MANIFEST=$MANIFEST H268_FIXTURE=${H268_FIXTURE_BIN:-/data/tsw/checkout/target/release/examples/direct_host_fixture} nohup bun /home/tsw/research/outside/h268/lab/src/lab.ts > "$L/lab.log" 2>&1 &
echo $! > "$L/lab.pid"
echo "lab $name pid $(cat "$L/lab.pid")"
