#!/bin/bash
# Ends with SIGKILL every process of this user whose environment names the data root $1 or whose program lies under it:
# the processes that one telling of the walk started (harness, daemon, the daemon's children, a gateway left over).
root=$1
me=$$
for p in $(ps -u "$(id -u)" -o pid=); do
  [ "$p" = "$me" ] && continue
  e=$(readlink "/proc/$p/exe" 2>/dev/null)
  hit=""
  case "$e" in "$root"/*) hit=exe;; esac
  if [ -z "$hit" ] && tr '\0' '\n' < "/proc/$p/environ" 2>/dev/null | grep -qx "XDG_DATA_HOME=$root"; then hit=env; fi
  [ -z "$hit" ] && continue
  echo "kill -9 $p ($hit) $(tr '\0' ' ' < "/proc/$p/cmdline" 2>/dev/null | cut -c1-110)"
  kill -9 "$p" 2>/dev/null
done
