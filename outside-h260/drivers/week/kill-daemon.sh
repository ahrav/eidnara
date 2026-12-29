#!/bin/bash
# kill-daemon.sh ROOT COPY: seat h260 helper W. While the driver of ROOT types a day, SIGKILLs the daemon of ROOT
# (pid from ROOT/d/eidnara/run/host-lifecycle.json, phase running, executable below ROOT/d), ends the driver and the
# harness processes it started, and copies the data root ROOT/d to COPY.
# Order: the driver is frozen with SIGSTOP, then its descendants (Pi, OpenCode), so that no harness starts a new
# daemon behind the kill; then the daemon gets SIGKILL; then the frozen processes and the daemon's children get SIGKILL.
ROOT=$1; COPY=$2
LIFE=$ROOT/d/eidnara/run/host-lifecycle.json
DRIVER=$(cat "$ROOT.pid")
flat=$(tr -d ' \n\t' < "$LIFE")
phase=$(grep -o '"phase":"[a-z]*"' <<<"$flat" | cut -d'"' -f4)
DPID=$(grep -o '"pid":[0-9]*' <<<"$flat" | cut -d: -f2)
[ "$phase" = running ] || { echo "the lifecycle record's phase is '$phase': nothing signalled"; exit 1; }
exe=$(readlink "/proc/$DPID/exe")
case "$exe" in "$ROOT"/d/*) ;; *) echo "pid $DPID runs '$exe', not a file below $ROOT/d: nothing signalled"; exit 1;; esac
kill -0 "$DRIVER" 2>/dev/null || { echo "the driver $DRIVER is gone: nothing signalled"; exit 1; }
# The pids below the given pid, without it, from one snapshot of the process table.
below() {
  ps -eo pid=,ppid= | awk -v top="$1" '{ parent[$1] = $2 } END { want[top] = 1; grew = 1
    while (grew) { grew = 0; for (p in parent) if (!(p in want) && (parent[p] in want)) { want[p] = 1; grew = 1 } }
    for (p in want) if (p != top) print p }'
}
kill -STOP "$DRIVER"
HARNESSES=$(below "$DRIVER")
[ -n "$HARNESSES" ] && kill -STOP $HARNESSES 2>/dev/null
CHILDREN=$(below "$DPID")
kill -KILL "$DPID"; killed=$?
date -u +"%Y-%m-%dT%H:%M:%S.%3NZ daemon $DPID got SIGKILL (kill exit $killed)"
kill -KILL "$DRIVER" $HARNESSES $CHILDREN 2>/dev/null
echo "driver $DRIVER, harness processes: $(echo $HARNESSES | wc -w), daemon children: $(echo $CHILDREN | wc -w)"
sleep 1
# Whatever else still carries this root in its environment or runs a file below it.
left=0
for p in /proc/[0-9]*; do
  pid=${p#/proc/}
  [ "$pid" = "$$" ] && continue
  exe=$(readlink "$p/exe" 2>/dev/null)
  hit=""
  case "$exe" in "$ROOT"/*) hit="exe $exe";; esac
  if [ -z "$hit" ] && tr '\0' '\n' < "$p/environ" 2>/dev/null | grep -q "^XDG_DATA_HOME=$ROOT/d$"; then hit="environment"; fi
  if [ -n "$hit" ]; then echo "also ending $pid ($(cat "$p/comm" 2>/dev/null); $hit)"; kill -KILL "$pid" 2>/dev/null; left=$((left + 1)); fi
done
echo "others ended: $left"
sleep 1
kill -0 "$DPID" 2>/dev/null && echo "daemon $DPID still there" || echo "daemon $DPID is gone"
kill -0 "$DRIVER" 2>/dev/null && echo "driver $DRIVER still there" || echo "driver $DRIVER is gone"
echo "lifecycle record left behind: $(tr -d ' \n\t' < "$LIFE" 2>/dev/null | grep -o '"phase":"[a-z]*"')"
mkdir -p "$COPY" && cp -a "$ROOT/d/." "$COPY/" && echo "copied $ROOT/d to $COPY"
