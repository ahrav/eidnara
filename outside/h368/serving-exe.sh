#!/bin/sh
# Outside seat h368: the SHA-256 of the file that serves, read from each daemon's own process (`/proc/<pid>/exe` of
# every `eidnara-host serve` of this user), without the processes that the first argument lists (those that ran
# before the run in hand started). Usage: serving-exe.sh "<pids to leave out>"
skip=" $1 "
for dir in /proc/[0-9]*; do
  pid=${dir#/proc/}
  case $skip in *" $pid "*) continue ;; esac
  [ -r "$dir/cmdline" ] || continue
  [ "$(tr '\0' ' ' < "$dir/cmdline" 2>/dev/null)" = "eidnara-host serve " ] || continue
  printf '%s\t%s\n' "$(sha256sum "$dir/exe" 2>/dev/null | cut -d' ' -f1)" "$(readlink "$dir/exe")"
done
