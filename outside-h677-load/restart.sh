#!/bin/bash
# usage: restart.sh <root> <projects dir>: stop, start, first complete Find; prints the seconds of each.
W=$(cat /data/tsw/tmp/h677.room); root="$1"; proj="$2"
export PATH=/opt/node/line-24/bin:$PATH
s0=$(date +%s.%N); "$W/s/daemon.sh" "$root" stop > "$W/restart.out" 2>&1; s1=$(date +%s.%N)
echo "stop: $(echo "$s1 - $s0" | bc) s: $(cut -c1-110 "$W/restart.out")"
ls -la "$root/eidnara/context/store.db" "$root/eidnara/context/kernel/kernel.sqlite" | awk '{print $5, $9}'
s2=$(date +%s.%N); "$W/s/daemon.sh" "$root" start > "$W/restart.out" 2>&1; s3=$(date +%s.%N)
echo "start: $(echo "$s3 - $s2" | bc) s: $(cut -c1-110 "$W/restart.out")"
cd "$W/s" && H677_ROOM="$W" bun run firstfind.ts "$root" "$proj" alice
