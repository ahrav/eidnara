#!/bin/bash
# idlewhat.sh: what an idle daemon does over a root that holds N records of one workspace: its /proc io counters over
# 30 s with no request, and its system calls over 10 s (strace -c -f), where the host allows the attach.
# usage: idlewhat.sh <run-name> <N>
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
RUN="$1"; N="$2"; R="iw$RUN"
OUT="$S/out/idlewhat-$RUN"; mkdir -p "$OUT"; rm -f "$OUT"/*
cd "$S" || exit 1
start_root "$R" || exit 1
bun rig/seed.ts "$R" ws-a "$MA" 0 "$N" 8 "$OUT/seed-a.txt" > "$OUT/seed.json"
quiet "$R" seeded
pid=$(jq -r '.pid' "$S/$R/eidnara/run/host-lifecycle.json")
cat "/proc/$pid/io" > "$OUT/io-1.txt"; t1=$(awk '{print $14 + $15}' "/proc/$pid/stat")
sleep 30
cat "/proc/$pid/io" > "$OUT/io-2.txt"; t2=$(awk '{print $14 + $15}' "/proc/$pid/stat")
paste "$OUT/io-1.txt" "$OUT/io-2.txt" | awk -v ticks="$((t2 - t1))" '{ printf "%s %d\n", $1, $4 - $2 } END { print "cpu_ticks: " ticks }' > "$OUT/io-delta-30s.txt"
timeout 12 strace -f -c -p "$pid" -o "$OUT/strace-c-10s.txt" > "$OUT/strace.err" 2>&1 &
sleep 10; kill -INT $! 2>/dev/null; wait $! 2>/dev/null
timeout 5 strace -f -tt -e trace=pread64,preadv,read,openat,fstat,newfstatat,statx,fdatasync,fsync,pwrite64 -p "$pid" -o "$OUT/strace-3s.txt" >> "$OUT/strace.err" 2>&1 &
sleep 3; kill -INT $! 2>/dev/null; wait $! 2>/dev/null
"$H" "$R" stop > /dev/null 2>&1
rm -rf "$S/$R"
cat "$OUT/io-delta-30s.txt"; head -25 "$OUT/strace-c-10s.txt" 2>/dev/null; head -c 300 "$OUT/strace.err"
echo "idlewhat $RUN done"
