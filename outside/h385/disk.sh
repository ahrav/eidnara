#!/usr/bin/env bash
# Outside seat h385: what N first starts write under N fresh data roots: the file system's used bytes before
# and behind them (df, after a sync), the roots' apparent bytes (du -sb), and the time of each first start.
# Usage: disk.sh <tip|proto|proto2> <N> <rundir>
set -u
here=$(cd "$(dirname "$0")" && pwd)
. "$here/lib.sh"
S=$(cat "$HOME/research/outside/scratch-path.txt")
tag=$1 N=$2 run=$3
BUILD=$S/$tag/build
DIGEST=$(head -c -1 "$BUILD/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
mkdir "$run" || exit 2
sync
before=$(df -B1 --output=used "$S" | tail -1)
starts=""
for i in $(seq 1 "$N"); do
    mk_org "$run/o$i"
    starts="$starts $(start_org "$run/o$i" | cut -d' ' -f1)"
done
sync
after=$(df -B1 --output=used "$S" | tail -1)
apparent=0
for i in $(seq 1 "$N"); do apparent=$((apparent + $(du -sb "$run/o$i/data" | cut -f1))); done
for i in $(seq 1 "$N"); do stop_org "$run/o$i"; rm -rf "$run/o$i"; done
printf 'build=%s N=%s used_delta_bytes=%s per_root=%s apparent_bytes=%s per_root=%s first_start_ms=[%s ]\n' \
    "$tag" "$N" "$((after - before))" "$(((after - before) / N))" "$apparent" "$((apparent / N))" "$starts" | tee "$run/disk.txt"
