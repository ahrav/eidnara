#!/bin/bash
# strace-probe.sh ROOT LABEL PATTERN DELAY: waits for the next line of ROOT.log that holds PATTERN, then DELAY seconds,
# and counts the system calls of ROOT's daemon for 5 seconds (the plain probe's passes) into ROOT/out/strace-LABEL.txt.
ROOT=$1; LABEL=$2; PATTERN=$3; DELAY=$4
have=$(grep -c "$PATTERN" "$ROOT.log")
for i in $(seq 1 1200); do
  now=$(grep -c "$PATTERN" "$ROOT.log")
  [ "$now" -gt "$have" ] && break
  sleep 0.5
done
sleep "$DELAY"
pid=""
for p in /proc/[0-9]*; do
  exe=$(readlink "$p/exe" 2>/dev/null)
  case "$exe" in "$ROOT"/d/*eidnara-host) pid=${p#/proc/};; esac
done
echo "$(date -u +%T) $LABEL: daemon $pid, behind: $(grep "$PATTERN" "$ROOT.log" | tail -1 | cut -c1-90)" >> "$ROOT/out/strace.log"
[ -n "$pid" ] && timeout -s INT 5 strace -f -c -p "$pid" -o "$ROOT/out/strace-$LABEL.txt" 2>/dev/null
echo "$(date -u +%T) $LABEL: done" >> "$ROOT/out/strace.log"
