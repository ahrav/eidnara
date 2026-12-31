#!/bin/bash
# t.sh <record id> <the state in the way> <the line as typed>: one line typed right, recorded (seat h389).
# `host` is the operator's shell function of the README's pinned-build block: eidnara-host under the data root
# of the shell (root a unless ROOT says otherwise). CENSUS=no leaves out the looks before and behind (for a state
# in which a look would itself change what is measured); TMO bounds the line (default 120 s).
S=/data/tsw/tmp/h389.lhcnPC
id=$1; state=$2; line=$3; root=${ROOT:-a}
pre="host() { XDG_DATA_HOME=$S/$root XDG_CONFIG_HOME=$S/cfg-$root ${EH:-/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host} \"\$@\"; }"
pre="$pre; hostint() { d=\$1; shift; XDG_DATA_HOME=$S/$root XDG_CONFIG_HOME=$S/cfg-$root timeout -s INT \$d ${EH:-/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host} \"\$@\"; }"
pre="$pre; eidnara() { ( cd $S/i && XDG_DATA_HOME=$S/$root XDG_CONFIG_HOME=$S/cfg-$root $S/i/node_modules/.bin/eidnara \"\$@\" ); }"
[ "${CENSUS:-yes}" = "yes" ] && before=$($S/rig/census.sh $root)
t0=$(date +%s%N)
timeout ${TMO:-120} env -i HOME=$S/home PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 P=$S/p X=$S/x bash -c "$pre; cd $S/p; $line" > $S/t/out.txt 2> $S/t/err.txt; rc=$?
ms=$(( ($(date +%s%N) - t0) / 1000000 ))
[ "${CENSUS:-yes}" = "yes" ] && after=$($S/rig/census.sh $root)
{
  echo "## $id"
  echo "state: $state"
  echo "\$ $line"
  echo "stdout: $(cat $S/t/out.txt)"
  echo "stderr: $(cat $S/t/err.txt)"
  echo "exit: $rc   wall: ${ms} ms   at: $(date -u +%H:%M:%S)"
  [ "${CENSUS:-yes}" = "yes" ] && echo "show before: $before" && echo "show behind: $after"
  echo
} | sed "s|$S|\$S|g" | tee -a ${LOG:-$S/out/states.log}
