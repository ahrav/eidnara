#!/bin/bash
# t.sh <trial id> <shell: a|b|none> <what the operator means> <the line as typed>: one slip, recorded (seat h357).
# `host` in the line is the operator's shell function of the README's pinned-build block: eidnara-host under the
# data root of that shell (a: the organization's own root, b: a second root that holds workspaces of the same names,
# none: a shell in which XDG_DATA_HOME is not set). $P is the folder that holds the projects.
S=/data/tsw/tmp/h357.yZYnu0
id=$1; sh=$2; means=$3; line=$4; [ "${line:0:1}" = "@" ] && line=$(cat "${line:1}")
case $sh in
  a|b) pre="host() { XDG_DATA_HOME=$S/$sh XDG_CONFIG_HOME=$S/cfg-$sh ${EH:-/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host} \"\$@\"; }" ;;
  none) pre="host() { ${EH:-/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host} \"\$@\"; }" ;;
esac
before=$($S/rig/census.sh)
env -i HOME=$S/home PATH=/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 P=$S/p bash -c "$pre; cd $S/p; $line" > $S/t/out.txt 2> $S/t/err.txt; rc=$?
after=$($S/rig/census.sh)
moved=""
read -ra B <<< "$before"; read -ra A <<< "$after"
for i in "${!B[@]}"; do [ "${B[$i]}" != "${A[$i]}" ] && moved="$moved ${B[$i]}->${A[$i]#*=}"; done
{
  echo "## $id (shell of root $sh)"
  echo "means: $means"
  echo "\$ $line"
  echo "stdout: $(cat $S/t/out.txt)"
  echo "stderr: $(cat $S/t/err.txt)"
  echo "exit: $rc"
  echo "before: $before"
  echo "after:  $after"
  echo "moved:${moved:- nothing}"
  echo
} | sed "s|$S|\$S|g" | tee -a ${LOG:-$S/out/slips.log}
