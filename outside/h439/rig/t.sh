#!/bin/bash
# t.sh <record id> <the line as typed>: one line of an operator, recorded with both streams, the exit status and the
# wall time (seat h439). `host` is the installed build's eidnara-host and `eidnara` the installed command line, both
# under the data root of the shell (root a unless ROOT says otherwise), with a home, a configuration directory and a
# temporary directory of the seat's own. LOG names the log (default out/acts.log). TMO bounds the line.
S=$(cat ~/research/outside/scratch-path.txt)
id=$1; line=$2; root=${ROOT:-a}
pre="host() { $S/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host \"\$@\"; }"
t0=$(date +%s%N)
timeout ${TMO:-120} env -i HOME=$S/home XDG_CONFIG_HOME=$S/cfg-$root XDG_DATA_HOME=$S/$root PATH=$S/i/node_modules/.bin:/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 P=$S/p X=$S/x D=$S/$root bash -c "$pre; cd $S/i; $line" > $S/t/out.txt 2> $S/t/err.txt; rc=$?
ms=$(( ($(date +%s%N) - t0) / 1000000 ))
{
  echo "## $id"
  echo "\$ $line"
  echo "stdout: $(cat $S/t/out.txt)"
  echo "stderr: $(cat $S/t/err.txt)"
  echo "exit: $rc   wall: ${ms} ms   at: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo
} | sed "s|$S|\$S|g" | tee -a ${LOG:-$S/out/acts.log}
