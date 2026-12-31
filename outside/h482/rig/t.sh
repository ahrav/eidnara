#!/bin/bash
# t.sh <root> <args...>: one line of the operator's, typed under one data root, recorded word for word (seat h482).
# Appends a record to $LOG (default out/walk.log): the line, standard output, standard error, the exit status.
S=/data/tsw/tmp/h482.IDlIqV
LOG=${LOG:-$S/out/walk.log}
root=$1; shift
n=$(( $(grep -c '^### R' "$LOG" 2>/dev/null || echo 0) + 1 ))
id=$(printf 'R%03d' $n)
o=$S/t/o.$$; e=$S/t/e.$$
$S/rig/host.sh $root "$@" > $o 2> $e < /dev/null; st=$?
{
  printf '### %s %s [root %s] %s\n' "$id" "$(date -u +%H:%M:%S)" "$root" "${NOTE:-}"
  printf '$ eidnara-host'; for a in "$@"; do case "$a" in *[\ \"\{\}=]*) printf " '%s'" "${a//$S/\$S}";; *) printf ' %s' "${a//$S/\$S}";; esac; done; printf '\n'
  printf 'stdout: '; if [ -s $o ]; then sed "s|$S|\$S|g" $o; else echo '(empty)'; fi
  printf 'stderr: '; if [ -s $e ]; then sed "s|$S|\$S|g" $e; else echo '(empty)'; fi
  printf 'exit: %s\n\n' $st
} >> "$LOG"
echo "$id exit $st"; sed "s|$S|\$S|g" $o | cut -c1-${CUT:-900}; sed "s|$S|\$S|g" $e | cut -c1-${CUT:-900} >&2
rm -f $o $e
exit $st
