#!/bin/bash
# killstart.sh ROOT MS: starts the tip's eidnara-host on ROOT and, MS milliseconds later, ends with SIGKILL every
# process whose program file is the tip's launcher or the generation it staged under ROOT (processes of this script's
# own start alone). Prints what stood at the kill and what `status` says behind it.
S=$(cat /home/tsw/h184-scratch-path)
L=/home/tsw/research/outside/lab
root=$1; ms=$2
"$L/host.sh" tip "$root" start+ > "$root.start.out" 2>&1 &
sleep "$(printf '%d.%03d' $((ms / 1000)) $((ms % 1000)))"
killed=""
for p in /proc/[0-9]*; do
  exe=$(readlink "$p/exe" 2>/dev/null) || continue
  case "$exe" in
    "$S/tipbuild/payload/bin/eidnara-host"*|"$root/eidnara/lifecycle/generations/"*) pid=${p#/proc/}; role=$(tr '\0' ' ' < "$p/cmdline" | cut -d' ' -f2); kill -9 "$pid" 2>/dev/null && killed="$killed $role:$pid";;
  esac
done
wait 2>/dev/null
sleep 0.2
answered=$(head -c 120 "$root.start.out" | tr -d '\n')
status=$("$L/host.sh" tip "$root" status 2>&1 | head -c 4000 | tr -d '\n')
state=$(echo "$status" | tr -d "\\" | sed -n 's/.*"state":"\([^"]*\)","reason":"\([^"]*\)","remediation":\([^,]*\),.*/\1 \2 \3/p' | tr -d '"')
echo "{\"ms\":$ms,\"killed\":\"$killed\",\"startAnswered\":$( [ -n "$answered" ] && echo true || echo false ),\"status\":\"$state\",\"wal\":\"$(stat -c %s "$root/eidnara/context/store.db-wal" 2>/dev/null)/$(stat -c %s "$root/eidnara/context/kernel/kernel.sqlite-wal" 2>/dev/null)\"}"
