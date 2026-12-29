#!/bin/bash
# week-kills.sh FIRST LAST: seat h260. For each number in FIRST..LAST, at once: a root of its own under w/m<n>, the week
# driver with a model that offers a memory for each user message (one day of 20 sessions, 30 turns), a SIGKILL of the
# root's daemon a random 2 to 30 s into the day (kill-daemon.sh: the driver and its harnesses are frozen first), a copy
# of the root, then a start with no model for 30 s, a clean stop and a second copy (after-kill.sh).
W=/data/tsw/tmp/h260.FVfAD5/w
HERE=/home/tsw/research/outside/h260/week
one() {
  n=$1
  root=$W/m$n
  "$HERE/run-any.sh" "$root" H203_DAYS=1 H203_TURNS=30 H203_PROBE=20 H203_INST=$W/inst
  for i in $(seq 1 240); do grep -q 'day 0 (behind the first start) recorded' "$root.log" 2>/dev/null && break; sleep 0.5; done
  grep -q 'day 0 (behind the first start) recorded' "$root.log" || { echo "m$n: the driver never reached its day"; "$HERE/stop-root.sh" "$root" > /dev/null 2>&1; return; }
  wait_s=$(( (RANDOM % 29) + 2 ))
  sleep "$wait_s"
  echo "m$n: kill $wait_s s into the day" > "$W/out/m$n.kill.txt"
  "$HERE/kill-daemon.sh" "$root" "$W/out/mk$n-before" >> "$W/out/m$n.kill.txt" 2>&1
  "$HERE/after-kill.sh" "$root" "$W/out/mk$n-after" >> "$W/out/m$n.kill.txt" 2>&1
  echo "m$n: done" >> "$W/out/m$n.kill.txt"
}
for n in $(seq "$1" "$2"); do one "$n" & done
wait
echo WEEK-KILLS-DONE
