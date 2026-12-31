#!/bin/bash
# t.sh <record id> <who> <the line as typed>: one line of an operator, recorded (seat h407).
# `host` is the operator's shell function of the README's pinned-build block: eidnara-host under the data root of
# the shell (root a unless ROOT says otherwise). LOG names the log (default out/acts.log). TMO bounds the line.
S=/data/tsw/tmp/h407.idhBxC
id=$1; who=$2; line=$3; root=${ROOT:-a}
pre="host() { XDG_DATA_HOME=$S/$root XDG_CONFIG_HOME=$S/cfg-$root ${EH:-/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host} \"\$@\"; }"
t0=$(date +%s%N)
timeout ${TMO:-120} env -i HOME=$S/home PATH=/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 P=$S/p X=${XDIR:-$S/x} D=$S/$root bash -c "$pre; cd $S/p; $line" > $S/t/out.txt 2> $S/t/err.txt; rc=$?
ms=$(( ($(date +%s%N) - t0) / 1000000 ))
{
  echo "## $id"
  echo "who: $who"
  echo "\$ $line"
  echo "stdout: $(cat $S/t/out.txt)"
  echo "stderr: $(cat $S/t/err.txt)"
  echo "exit: $rc   wall: ${ms} ms   at: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo
} | sed "s|$S|\$S|g" | tee -a ${LOG:-$S/out/acts.log}
