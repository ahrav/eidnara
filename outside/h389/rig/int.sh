#!/bin/bash
# int.sh <record id> <seconds> <args of eidnara-host...>: the line, ended by SIGINT <seconds> behind its start (the operator's
# Ctrl-C; `timeout -s INT --preserve-status` sends it and hands on the line's own status); `show` before and behind.
S=/data/tsw/tmp/h389.lhcnPC; id=$1; d=$2; shift 2
before=$($S/rig/census.sh a)
timeout -s INT --preserve-status $d env -i HOME=$S/home XDG_CONFIG_HOME=$S/cfg-a XDG_DATA_HOME=$S/a PATH=/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 ${EH:-/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host} "$@" > $S/t/i.out 2> $S/t/i.err; rc=$?
after=$($S/rig/census.sh a)
{
  echo "## $id"
  echo "state: the operator's Ctrl-C (SIGINT to the line's process) $d s behind its start"
  echo "\$ host $*"
  echo "stdout: $(cat $S/t/i.out)"
  echo "stderr: $(cat $S/t/i.err)"
  echo "exit: $rc (128+2 is an end by SIGINT)"
  echo "show before: $before"
  echo "show behind: $after"
  echo
} | sed "s|$S|\$S|g" | tee -a ${LOG:-$S/out/states.log}
