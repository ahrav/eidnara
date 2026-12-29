#!/bin/bash
# Prints "pid exe args" of each process of this user whose program lies under the data root $1: the daemon of that root.
for p in $(ps -u "$(id -u)" -o pid=); do
  e=$(readlink "/proc/$p/exe" 2>/dev/null) || continue
  case "$e" in "$1"/*) echo "$p $e $(tr '\0' ' ' < "/proc/$p/cmdline" | cut -c1-160)";; esac
done
