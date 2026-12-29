#!/bin/bash
# stop-root.sh ROOT...: ends seat h255's driver of each ROOT, the harness processes it started there, and the daemon of ROOT.
for ROOT in "$@"; do
  [ -f "$ROOT.pid" ] && kill "$(cat "$ROOT.pid")" 2>/dev/null
done
sleep 1
for p in /proc/[0-9]*; do
  pid=${p#/proc/}
  [ "$pid" = "$$" ] && continue
  home=$(tr '\0' '\n' < "$p/environ" 2>/dev/null | grep '^XDG_DATA_HOME=' | head -1)
  exe=$(readlink "$p/exe" 2>/dev/null)
  for ROOT in "$@"; do
    if [ "$home" = "XDG_DATA_HOME=$ROOT/d" ] || [ "${exe#$ROOT/}" != "$exe" ]; then
      echo "ending $pid ($(cat "$p/comm" 2>/dev/null)) of $(basename "$ROOT")"
      kill "$pid" 2>/dev/null
    fi
  done
done
