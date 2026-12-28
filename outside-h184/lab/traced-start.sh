#!/bin/bash
# traced-start.sh ROOT TRACE [LINGER_S]: starts the tip's eidnara-host on ROOT under strace (which follows the daemon
# it leaves behind), asks status once it answers, lets the daemon run LINGER_S seconds, stops it and waits for strace.
S=$(cat /home/tsw/h184-scratch-path)
L=/home/tsw/research/outside/lab
root=$1; trace=$2; linger=${3:-10}
calls=openat,pread64,pwrite64,write,unlink,unlinkat,rename,renameat,renameat2,ftruncate,fsync,fdatasync,mkdir,mkdirat,rmdir
t0=$(date +%s.%N)
H184_WRAP="strace -f -y -ttt -s 0 -e trace=$calls -o $trace" "$L/host.sh" "${H184_BUILD:-tip}" "$root" start+ > "$trace.start.json" 2>"$trace.start.err" &
echo $! > "$trace.pid"
for i in $(seq 1 200); do grep -q '"command":"start"' "$trace.start.json" 2>/dev/null && break; sleep 0.05; done
t1=$(date +%s.%N)
"$L/host.sh" "${H184_BUILD:-tip}" "$root" status > "$trace.status1.json" 2>&1
sleep "$linger"
"$L/host.sh" "${H184_BUILD:-tip}" "$root" status > "$trace.status2.json" 2>&1
t2=$(date +%s.%N)
"$L/host.sh" "${H184_BUILD:-tip}" "$root" stop > "$trace.stop.json" 2>&1
t3=$(date +%s.%N)
timeout 60 tail --pid="$(cat "$trace.pid")" -f /dev/null
echo "start answered after $(echo "$t1 - $t0" | bc) s; stop took $(echo "$t3 - $t2" | bc) s; trace lines: $(wc -l < "$trace")"
cut -c1-260 "$trace.start.json"; echo; cut -c1-260 "$trace.status1.json"; echo
