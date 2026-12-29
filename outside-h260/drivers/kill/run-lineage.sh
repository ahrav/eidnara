#!/bin/bash
# run-lineage.sh <lineage> <kills> <deadline-epoch-ms>: starts one lineage in the background.
# Log: /data/tsw/tmp/h260.FVfAD5/k/L<lineage>.log   Pid: /data/tsw/tmp/h260.FVfAD5/k/L<lineage>.pid
export PATH=/opt/node/line-24/bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.cargo/bin
K=/data/tsw/tmp/h260.FVfAD5/k
N=$1
B=$K/L$N
mkdir -p "$B/home" "$B/cfg" "$B/xdata" "$B/cache" "$B/t"
chmod 700 "$B" "$B/home" "$B/cfg" "$B/xdata" "$B/cache" "$B/t"
export HOME=$B/home XDG_CONFIG_HOME=$B/cfg XDG_DATA_HOME=$B/xdata XDG_CACHE_HOME=$B/cache TMPDIR=$B/t
export CARGO_HOME=/home/tsw/.cargo RUSTUP_HOME=/home/tsw/.rustup
cd /data/tsw/checkout/packages/e2e-tests || exit 1
nohup bun /home/tsw/research/outside/h260/kill/lineage.ts "$N" "${2:-28}" "${3:-$(( ($(date +%s) + 2700) * 1000 ))}" > "$K/L$N.log" 2>&1 &
echo $! > "$K/L$N.pid"
