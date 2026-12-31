#!/bin/bash
# cli.sh <record id> <args...>: the installed product's `eidnara` (the README's Install block, in $S/i) under data root
# a, with the seat's own home, configuration directory and temporary directory; one record in out/cli.log (seat h407).
S=/data/tsw/tmp/h407.idhBxC
id=$1; shift
cd $S/i || exit 1
timeout 120 env -i HOME=$S/home XDG_CONFIG_HOME=$S/cfg-a XDG_DATA_HOME=$S/a PATH=$S/i/node_modules/.bin:/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 eidnara "$@" > $S/t/cli.out 2> $S/t/cli.err; rc=$?
{
  echo "## $id"
  echo "\$ eidnara $*"
  echo "stdout: $(cat $S/t/cli.out)"
  echo "stderr: $(cat $S/t/cli.err)"
  echo "exit: $rc   at: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo
} | sed "s|$S|\$S|g" | tee -a $S/out/cli.log
